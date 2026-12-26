#pragma once
#include <QDialog>
#include <QDialogButtonBox>
#include <QJsonDocument>
#include <QJsonObject>
#include <QLabel>
#include <QMessageBox>
#include <QPlainTextEdit>
#include <QProcess>
#include <QPushButton>
#include <QVBoxLayout>
#include <functional>

namespace SoftwareUpdate {
inline void check(QWidget *owner, const QString &helper, std::function<bool()> busy)
{
    if (owner->property("releaseCheck").toBool())
        return;
    if (busy()) {
        QMessageBox::information(owner, QObject::tr("软件更新"), QObject::tr("请在当前任务结束后再更新。"));
        return;
    }
    owner->setProperty("releaseCheck", true);
    auto *process = new QProcess(owner);
    auto *dialog = new QDialog(owner);
    dialog->setAttribute(Qt::WA_DeleteOnClose);
    dialog->setWindowTitle(QObject::tr("软件更新"));
    dialog->setWindowModality(Qt::WindowModal);
    dialog->resize(436, 266);
    auto *layout = new QVBoxLayout(dialog);
    layout->setContentsMargins(24, 22, 24, 20);
    layout->setSpacing(14);
    auto *title = new QLabel(QObject::tr("正在检查更新…"));
    title->setTextFormat(Qt::PlainText);
    title->setWordWrap(true);
    auto font = title->font();
    font.setBold(true);
    font.setPointSizeF(qMax(13.0, font.pointSizeF() + 3));
    title->setFont(font);
    layout->addWidget(title);
    auto *notes = new QPlainTextEdit;
    notes->setReadOnly(true);
    notes->setFrameShape(QFrame::NoFrame);
    notes->setPlaceholderText(QObject::tr("正在获取最新正式版信息"));
    layout->addWidget(notes);
    auto *buttons = new QDialogButtonBox;
    auto *cancel = buttons->addButton(QObject::tr("关闭"), QDialogButtonBox::RejectRole);
    QObject::connect(cancel, &QPushButton::clicked, dialog, &QDialog::reject);
    layout->addWidget(buttons);
    QObject::connect(dialog, &QDialog::finished, owner, [owner](int) {
        owner->setProperty("releaseCheck", false);
    });
    QObject::connect(process, &QProcess::errorOccurred, dialog, [=](QProcess::ProcessError e) {
        if (e == QProcess::FailedToStart) {
            title->setText(QObject::tr("检查未完成"));
            notes->setPlainText(QObject::tr("更新组件不可用，请检查安装包。"));
            process->deleteLater();
        }
    });
    QObject::connect(process, &QProcess::finished, process, &QObject::deleteLater);
    QObject::connect(process, &QProcess::finished, dialog, [=](int code, QProcess::ExitStatus) {
        const auto result = QJsonDocument::fromJson(process->readAllStandardOutput()).object();
        if (code || !result.contains("offer")) {
            title->setText(QObject::tr("检查未完成"));
            notes->setPlainText(result.value("error").toString(QObject::tr("请检查网络和安装状态后重试。")));
            return;
        }
        const auto update = result.value("offer").toObject();
        const auto current = result.value("current").toString();
        if (update.isEmpty()) {
            title->setText(QObject::tr("已是最新正式版本或暂无正式更新"));
            notes->setPlainText(QObject::tr("当前版本 %1").arg(current));
            return;
        }
        title->setText(QObject::tr("更新至 %1").arg(update.value("tag").toString()));
        const auto size = QString::number(update.value("size").toDouble()/1000000.0, 'f', 1);
        notes->setPlainText(QObject::tr("当前版本 %1   ·   %2 MB\n\n").arg(current, size)
                            + update.value("notes").toString());
        cancel->setText(QObject::tr("稍后"));
        auto *go = buttons->addButton(QObject::tr("立即更新"), QDialogButtonBox::AcceptRole);
        go->setStyleSheet("QPushButton{background:#176bcb;color:white;border-radius:14px;padding:7px 18px;}");
        go->setAutoDefault(false);
        cancel->setDefault(true);
        QObject::connect(go, &QPushButton::clicked, dialog, [=] {
            if (busy()) {
                title->setText(QObject::tr("请等待当前任务结束"));
                return;
            }
            go->setEnabled(false);
            if (!QProcess::startDetached("/usr/bin/python3", {"-I", "-B", helper,
                                         "--install", update.value("token").toString()})) {
                title->setText(QObject::tr("后台更新未能启动，请重试"));
                go->setEnabled(true);
                return;
            }
            dialog->accept();
        });
    });
    dialog->open();
    process->start("/usr/bin/python3", {"-I", "-B", helper});
}
}
