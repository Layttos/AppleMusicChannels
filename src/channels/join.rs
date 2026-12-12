use crate::channels::{
    manager::ChannelManager,
    models::{Channel, Participant},
};

impl ChannelManager {
    pub fn join(
        &mut self,
        channel_id: u64,
        participant: Participant,
    ) -> Result<&Channel, &'static str> {
        let channel = self
            .channels
            .get_mut(&channel_id)
            .ok_or("Channel not found")?;

        if channel
            .participants
            .iter()
            .any(|p| p.user_id == participant.user_id)
        {
            return Err("Participant already in!");
        }

        channel.participants.push(participant);

        Ok(channel)
    }
}
