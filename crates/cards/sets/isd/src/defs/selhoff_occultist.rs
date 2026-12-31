use crate::helpers::this_or;
use crate::ids::SELHOFF_OCCULTIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Selhoff Occultist: Whenever this creature or another creature dies, target player mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELHOFF_OCCULTIST,
        "Selhoff Occultist",
        "{2}{U}",
        &["Human", "Rogue"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(this_or(ObjectFilter::creature())),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature or another creature dies, target player mills a card."),
    )
}
