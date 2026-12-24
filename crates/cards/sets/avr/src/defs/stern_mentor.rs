use crate::ids::STERN_MENTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Stern Mentor: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, each of those creatures has "{T}: Target player mills two cards."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STERN_MENTOR,
        "Stern Mentor",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text("{T}: Target player mills two cards."),
    ))
}
