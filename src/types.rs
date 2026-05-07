#[derive(Clone, Copy, PartialEq)]
pub enum GroupType {
    Home,
    Trip,
    Couple,
    Other,
}

#[derive(Clone, Copy, PartialEq)]
pub enum TransactionType {
    Pending,
    Cancelled,
    Failed,
    Success,
}

#[derive(Clone, Copy, PartialEq)]
pub enum SplitType {
    Equal,
    Percentage,
    Exact,
}

#[derive(Clone, Copy, PartialEq)]
pub enum GroupRole {
    Admin,
    Member,
}

#[derive(Clone, Copy, PartialEq)]
enum ActivityType {
    ExpenseCreated,
    ExpenseUpdated,
    ExpenseDeleted,
    TransactionCreated,
    TransactionSettled,
    MemberJoined,
    MemberLeft,
}

#[derive(Clone, PartialEq)]
pub struct User {
    pub id: u32,
    pub name: String,
    pub email: String,
    pub payment_link: Option<String>,
}

#[derive(Clone, PartialEq)]
pub struct Group {
    pub id: u32,
    pub name: String,
    pub link: String,
    pub group_type: GroupType,
    pub currency: String,
    pub created_by: User,
    pub members: Vec<User>,
    pub simplified_debts: bool,
    pub whiteboard: Option<String>,
    pub default_split_type: SplitType,
}
