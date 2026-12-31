#![allow(clippy::too_many_arguments)]
use crate::pool::Db;
use crate::repos::messaging::NewMessage;
use crate::repos::workflows::{ExecutionUpdate, NewExecution};
use crate::repos::{accounts, automation, messaging, orders, users, workflows};
use gcbot_core::error::AppResult;
use gcbot_core::models::*;
use serde_json::Value;
use std::collections::HashMap;

impl Db {
    pub fn count_users(&self) -> AppResult<i64> {
        users::count_users(self)
    }

    pub fn create_user(
        &self,
        username: &str,
        password_hash: &str,
        display_name: Option<&str>,
        role: &str,
        now: i64,
    ) -> AppResult<User> {
        users::create_user(self, username, password_hash, display_name, role, now)
    }

    pub fn create_first_user(
        &self,
        username: &str,
        password_hash: &str,
        display_name: Option<&str>,
        role: &str,
        now: i64,
    ) -> AppResult<Option<User>> {
        users::create_first_user(self, username, password_hash, display_name, role, now)
    }

    pub fn find_user_by_username(&self, username: &str) -> AppResult<Option<User>> {
        users::find_user_by_username(self, username)
    }

    pub fn find_user_by_id(&self, id: i64) -> AppResult<Option<User>> {
        users::find_user_by_id(self, id)
    }

    pub fn create_session(
        &self,
        id_hash: &str,
        user_id: i64,
        expires_at: i64,
        user_agent: Option<&str>,
        ip: Option<&str>,
        now: i64,
    ) -> AppResult<()> {
        users::create_session(self, id_hash, user_id, expires_at, user_agent, ip, now)
    }

    pub fn get_session(&self, id_hash: &str) -> AppResult<Option<SessionInfo>> {
        users::get_session(self, id_hash)
    }

    pub fn delete_session(&self, id_hash: &str) -> AppResult<()> {
        users::delete_session(self, id_hash)
    }

    pub fn delete_expired_sessions(&self, now: i64) -> AppResult<usize> {
        users::delete_expired_sessions(self, now)
    }

    pub fn touch_session(&self, id_hash: &str, now: i64) -> AppResult<()> {
        users::touch_session(self, id_hash, now)
    }

    pub fn get_setting(&self, key: &str) -> AppResult<Option<String>> {
        users::get_setting(self, key)
    }

    pub fn get_all_settings(&self) -> AppResult<HashMap<String, String>> {
        users::get_all_settings(self)
    }

    pub fn set_setting(
        &self,
        key: &str,
        value: &str,
        updated_by: Option<i64>,
        now: i64,
    ) -> AppResult<()> {
        users::set_setting(self, key, value, updated_by, now)
    }

    pub fn set_secret(
        &self,
        name: &str,
        ciphertext: &[u8],
        nonce: &[u8],
        key_version: i64,
        updated_by: Option<i64>,
        now: i64,
    ) -> AppResult<()> {
        users::set_secret(self, name, ciphertext, nonce, key_version, updated_by, now)
    }

    pub fn get_secret(&self, name: &str) -> AppResult<Option<(Vec<u8>, Vec<u8>, i64)>> {
        users::get_secret(self, name)
    }

    pub fn delete_secret(&self, name: &str) -> AppResult<()> {
        users::delete_secret(self, name)
    }

    pub fn add_audit(
        &self,
        user_id: Option<i64>,
        action: &str,
        resource_type: Option<&str>,
        resource_id: Option<&str>,
        detail_json: Option<&str>,
        ip: Option<&str>,
        now: i64,
    ) -> AppResult<()> {
        users::add_audit(
            self,
            user_id,
            action,
            resource_type,
            resource_id,
            detail_json,
            ip,
            now,
        )
    }

    pub fn list_audit_logs(&self, limit: i64, offset: i64) -> AppResult<Vec<serde_json::Value>> {
        users::list_audit_logs(self, limit, offset)
    }

    pub fn require_user_exists(&self, id: i64) -> AppResult<User> {
        users::require_user_exists(self, id)
    }

    pub fn list_accounts(&self) -> AppResult<Vec<Account>> {
        accounts::list_accounts(self)
    }

    pub fn get_account(&self, id: &str) -> AppResult<Option<Account>> {
        accounts::get_account(self, id)
    }

    pub fn create_account(
        &self,
        id: &str,
        name: &str,
        platform_user_id: Option<&str>,
        nickname: Option<&str>,
        remark: &str,
        enabled: bool,
        now: i64,
    ) -> AppResult<Account> {
        accounts::create_account(
            self,
            id,
            name,
            platform_user_id,
            nickname,
            remark,
            enabled,
            now,
        )
    }

    pub fn update_account(
        &self,
        id: &str,
        name: &str,
        platform_user_id: Option<&str>,
        nickname: Option<&str>,
        remark: &str,
        enabled: bool,
        now: i64,
    ) -> AppResult<Option<Account>> {
        accounts::update_account(
            self,
            id,
            name,
            platform_user_id,
            nickname,
            remark,
            enabled,
            now,
        )
    }

    pub fn find_account_by_platform_uid(
        &self,
        platform_user_id: &str,
    ) -> AppResult<Option<Account>> {
        accounts::find_account_by_platform_uid(self, platform_user_id)
    }

    pub fn delete_account(&self, id: &str) -> AppResult<bool> {
        accounts::delete_account(self, id)
    }

    pub fn set_account_cookies(
        &self,
        account_id: &str,
        ciphertext: &[u8],
        nonce: &[u8],
        key_version: i64,
        now: i64,
    ) -> AppResult<()> {
        accounts::set_account_cookies(self, account_id, ciphertext, nonce, key_version, now)
    }

    pub fn get_account_cookies(
        &self,
        account_id: &str,
    ) -> AppResult<Option<(Vec<u8>, Vec<u8>, i64)>> {
        accounts::get_account_cookies(self, account_id)
    }

    pub fn has_cookies(&self, account_id: &str) -> AppResult<bool> {
        accounts::has_cookies(self, account_id)
    }

    pub fn get_account_status(&self, account_id: &str) -> AppResult<AccountStatus> {
        accounts::get_account_status(self, account_id)
    }

    pub fn list_account_statuses(&self) -> AppResult<HashMap<String, AccountStatus>> {
        accounts::list_account_statuses(self)
    }

    pub fn set_connected(
        &self,
        account_id: &str,
        connected: bool,
        error: Option<&str>,
        now: i64,
    ) -> AppResult<()> {
        accounts::set_connected(self, account_id, connected, error, now)
    }

    pub fn touch_heartbeat(&self, account_id: &str, now: i64) -> AppResult<()> {
        accounts::touch_heartbeat(self, account_id, now)
    }

    pub fn touch_token_refresh(&self, account_id: &str, now: i64) -> AppResult<()> {
        accounts::touch_token_refresh(self, account_id, now)
    }

    pub fn set_account_error(
        &self,
        account_id: &str,
        error: Option<&str>,
        now: i64,
    ) -> AppResult<()> {
        accounts::set_account_error(self, account_id, error, now)
    }

    pub fn update_account_avatar(
        &self,
        account_id: &str,
        nickname: Option<&str>,
        avatar_url: Option<&str>,
        now: i64,
    ) -> AppResult<()> {
        accounts::update_account_avatar(self, account_id, nickname, avatar_url, now)
    }

    pub fn list_conversations(
        &self,
        account_id: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> AppResult<Vec<Conversation>> {
        messaging::list_conversations(self, account_id, limit, offset)
    }

    pub fn count_conversations(&self, account_id: Option<&str>) -> AppResult<i64> {
        messaging::count_conversations(self, account_id)
    }

    pub fn get_conversation(&self, id: i64) -> AppResult<Option<Conversation>> {
        messaging::get_conversation(self, id)
    }

    pub fn find_or_create_conversation(
        &self,
        account_id: &str,
        chat_id: &str,
        buyer_id: Option<&str>,
        buyer_name: Option<&str>,
        buyer_avatar_url: Option<&str>,
        now: i64,
    ) -> AppResult<Conversation> {
        messaging::find_or_create_conversation(
            self,
            account_id,
            chat_id,
            buyer_id,
            buyer_name,
            buyer_avatar_url,
            now,
        )
    }

    pub fn update_conversation_preview(
        &self,
        conversation_id: i64,
        last_message: &str,
        last_message_at: i64,
        unread_increment: i64,
        now: i64,
    ) -> AppResult<()> {
        messaging::update_conversation_preview(
            self,
            conversation_id,
            last_message,
            last_message_at,
            unread_increment,
            now,
        )
    }

    pub fn mark_conversation_read(&self, conversation_id: i64, now: i64) -> AppResult<bool> {
        messaging::mark_conversation_read(self, conversation_id, now)
    }

    pub fn update_conversation_profile(
        &self,
        conversation_id: i64,
        buyer_name: Option<&str>,
        avatar_url: Option<&str>,
        now: i64,
    ) -> AppResult<()> {
        messaging::update_conversation_profile(self, conversation_id, buyer_name, avatar_url, now)
    }

    pub fn update_conversation_avatar(
        &self,
        conversation_id: i64,
        avatar_url: &str,
        now: i64,
    ) -> AppResult<()> {
        messaging::update_conversation_avatar(self, conversation_id, avatar_url, now)
    }

    pub fn insert_message(&self, msg: &NewMessage<'_>) -> AppResult<Option<Message>> {
        messaging::insert_message(self, msg)
    }

    pub fn list_messages(
        &self,
        conversation_id: i64,
        limit: i64,
        before_id: Option<i64>,
    ) -> AppResult<Vec<Message>> {
        messaging::list_messages(self, conversation_id, limit, before_id)
    }

    pub fn message_exists(
        &self,
        conversation_id: i64,
        direction: &str,
        content: &str,
        media_url: Option<&str>,
        platform_time_at: Option<i64>,
    ) -> AppResult<bool> {
        messaging::message_exists(
            self,
            conversation_id,
            direction,
            content,
            media_url,
            platform_time_at,
        )
    }

    pub fn get_user_avatar(&self, user_id: &str) -> AppResult<Option<UserAvatar>> {
        messaging::get_user_avatar(self, user_id)
    }

    pub fn upsert_user_avatar(&self, avatar: &UserAvatar) -> AppResult<()> {
        messaging::upsert_user_avatar(self, avatar)
    }

    pub fn upsert_order(&self, o: &Order) -> AppResult<Order> {
        orders::upsert_order(self, o)
    }

    pub fn get_order(&self, order_id: &str) -> AppResult<Option<Order>> {
        orders::get_order(self, order_id)
    }

    pub fn list_orders(
        &self,
        account_id: Option<&str>,
        status_key: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> AppResult<Vec<Order>> {
        orders::list_orders(self, account_id, status_key, limit, offset)
    }

    pub fn count_orders(
        &self,
        account_id: Option<&str>,
        status_key: Option<&str>,
    ) -> AppResult<i64> {
        orders::count_orders(self, account_id, status_key)
    }

    pub fn count_orders_by_status(&self) -> AppResult<Vec<(String, i64)>> {
        orders::count_orders_by_status(self)
    }

    pub fn list_autoreply_rules(&self, account_id: Option<&str>) -> AppResult<Vec<AutoReplyRule>> {
        automation::list_autoreply_rules(self, account_id)
    }

    pub fn get_autoreply_rule(&self, id: i64) -> AppResult<Option<AutoReplyRule>> {
        automation::get_autoreply_rule(self, id)
    }

    pub fn insert_autoreply_rule(&self, r: &AutoReplyRule, now: i64) -> AppResult<AutoReplyRule> {
        automation::insert_autoreply_rule(self, r, now)
    }

    pub fn update_autoreply_rule(
        &self,
        id: i64,
        r: &AutoReplyRule,
        now: i64,
    ) -> AppResult<Option<AutoReplyRule>> {
        automation::update_autoreply_rule(self, id, r, now)
    }

    pub fn delete_autoreply_rule(&self, id: i64) -> AppResult<bool> {
        automation::delete_autoreply_rule(self, id)
    }

    pub fn list_autosell_rules(&self, account_id: Option<&str>) -> AppResult<Vec<AutoSellRule>> {
        automation::list_autosell_rules(self, account_id)
    }

    pub fn get_autosell_rule(&self, id: i64) -> AppResult<Option<AutoSellRule>> {
        automation::get_autosell_rule(self, id)
    }

    pub fn insert_autosell_rule(&self, r: &AutoSellRule, now: i64) -> AppResult<AutoSellRule> {
        automation::insert_autosell_rule(self, r, now)
    }

    pub fn update_autosell_rule(
        &self,
        id: i64,
        r: &AutoSellRule,
        now: i64,
    ) -> AppResult<Option<AutoSellRule>> {
        automation::update_autosell_rule(self, id, r, now)
    }

    pub fn delete_autosell_rule(&self, id: i64) -> AppResult<bool> {
        automation::delete_autosell_rule(self, id)
    }

    pub fn add_stock_items(&self, rule_id: i64, contents: &[String], now: i64) -> AppResult<usize> {
        automation::add_stock_items(self, rule_id, contents, now)
    }

    pub fn list_stock(&self, rule_id: i64, status: Option<&str>) -> AppResult<Vec<StockItem>> {
        automation::list_stock(self, rule_id, status)
    }

    pub fn stock_stats(&self, rule_id: i64) -> AppResult<StockStats> {
        automation::stock_stats(self, rule_id)
    }

    pub fn consume_stock(
        &self,
        rule_id: i64,
        order_id: &str,
        now: i64,
    ) -> AppResult<Option<String>> {
        automation::consume_stock(self, rule_id, order_id, now)
    }

    pub fn clear_stock(&self, rule_id: i64, only_used: bool) -> AppResult<usize> {
        automation::clear_stock(self, rule_id, only_used)
    }

    pub fn delete_stock_item(&self, id: i64) -> AppResult<bool> {
        automation::delete_stock_item(self, id)
    }

    pub fn add_delivery_log(&self, log: &DeliveryLog, now: i64) -> AppResult<i64> {
        automation::add_delivery_log(self, log, now)
    }

    pub fn list_delivery_logs(&self, limit: i64, offset: i64) -> AppResult<Vec<DeliveryLog>> {
        automation::list_delivery_logs(self, limit, offset)
    }

    pub fn has_delivered(&self, order_id: &str) -> AppResult<bool> {
        automation::has_delivered(self, order_id)
    }

    pub fn require_rule_exists(&self, id: i64) -> AppResult<()> {
        automation::require_rule_exists(self, id)
    }

    pub fn list_workflows(&self) -> AppResult<Vec<Workflow>> {
        workflows::list_workflows(self)
    }

    pub fn get_workflow(&self, id: i64) -> AppResult<Option<Workflow>> {
        workflows::get_workflow(self, id)
    }

    pub fn get_default_workflow(&self) -> AppResult<Option<Workflow>> {
        workflows::get_default_workflow(self)
    }

    pub fn create_workflow(
        &self,
        name: &str,
        description: &str,
        definition: &WorkflowDefinition,
        is_default: bool,
        now: i64,
    ) -> AppResult<Workflow> {
        workflows::create_workflow(self, name, description, definition, is_default, now)
    }

    pub fn update_workflow(
        &self,
        id: i64,
        name: &str,
        description: &str,
        definition: &WorkflowDefinition,
        is_default: bool,
        enabled: bool,
        now: i64,
    ) -> AppResult<Option<Workflow>> {
        workflows::update_workflow(
            self,
            id,
            name,
            description,
            definition,
            is_default,
            enabled,
            now,
        )
    }

    pub fn delete_workflow(&self, id: i64) -> AppResult<bool> {
        workflows::delete_workflow(self, id)
    }

    pub fn set_default_workflow(&self, id: i64, now: i64) -> AppResult<bool> {
        workflows::set_default_workflow(self, id, now)
    }

    pub fn create_execution(&self, e: &NewExecution<'_>) -> AppResult<i64> {
        workflows::create_execution(self, e)
    }

    pub fn get_execution(&self, id: i64) -> AppResult<Option<WorkflowExecution>> {
        workflows::get_execution(self, id)
    }

    pub fn has_active_execution(&self, order_id: &str) -> AppResult<bool> {
        workflows::has_active_execution(self, order_id)
    }

    pub fn list_waiting_executions(&self, account_id: &str) -> AppResult<Vec<WorkflowExecution>> {
        workflows::list_waiting_executions(self, account_id)
    }

    pub fn list_executions_by_workflow(
        &self,
        workflow_id: i64,
        limit: i64,
    ) -> AppResult<Vec<WorkflowExecution>> {
        workflows::list_executions_by_workflow(self, workflow_id, limit)
    }

    pub fn list_executions(&self, limit: i64, offset: i64) -> AppResult<Vec<WorkflowExecution>> {
        workflows::list_executions(self, limit, offset)
    }

    pub fn update_execution(&self, id: i64, u: &ExecutionUpdate<'_>) -> AppResult<()> {
        workflows::update_execution(self, id, u)
    }

    pub fn next_step_seq(&self, execution_id: i64) -> AppResult<i64> {
        workflows::next_step_seq(self, execution_id)
    }

    pub fn add_workflow_step(
        &self,
        execution_id: i64,
        seq: i64,
        node_id: &str,
        node_type: &str,
        status: &str,
        output_path: Option<&str>,
        detail: Option<&Value>,
        error_message: Option<&str>,
        started_at: i64,
        finished_at: Option<i64>,
    ) -> AppResult<i64> {
        workflows::add_workflow_step(
            self,
            execution_id,
            seq,
            node_id,
            node_type,
            status,
            output_path,
            detail,
            error_message,
            started_at,
            finished_at,
        )
    }

    pub fn list_steps(&self, execution_id: i64) -> AppResult<Vec<WorkflowStep>> {
        workflows::list_steps(self, execution_id)
    }
}
