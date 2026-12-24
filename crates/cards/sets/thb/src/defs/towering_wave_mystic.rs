use crate::ids::TOWERING_WAVE_MYSTIC;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Towering-Wave Mystic: Whenever this creature deals damage, target player mills that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOWERING_WAVE_MYSTIC,
        "Towering-Wave Mystic",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage_at_least(ObjectFilter::attached_self(), 1),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature deals damage, target player mills that many cards."),
    )
}
