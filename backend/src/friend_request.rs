/// Outcome of attempting to send a friend request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendFriendRequestOutcome {
    Sent,
    SelfAdd,
    TargetNotFound,
    AlreadyFriends,
    AlreadyPending,
    Blocked,
}
