use crate::ids::FESTIVAL_OF_THE_GUILDPACT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, PlayerRef};

// Festival of the Guildpact: Prevent the next X damage that would be dealt to you this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        FESTIVAL_OF_THE_GUILDPACT,
        "Festival of the Guildpact",
        "{X}{W}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::DamageShield(
                DamageShield::to(DamageTo::Players(PlayerRef::Controller)).next(Amount::X),
            ),
            Effect::draw(1),
        ]),
    )
}
