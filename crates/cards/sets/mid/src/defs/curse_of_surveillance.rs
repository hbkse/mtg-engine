use crate::helpers::*;
use crate::ids::CURSE_OF_SURVEILLANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{
    ControllerFilter, ObjectFilter, Predicate, TargetFilter, TargetSpec,
};
use mtg_engine_core::turn::Step;

// Curse of Surveillance: Enchant player
// At the beginning of enchanted player's upkeep, any number of target players other than that player each draw cards equal to the number of Curses attached to that player.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_SURVEILLANCE,
        "Curse of Surveillance",
        "{4}{U}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::EnchantedPlayer),
            vec![TargetSpec::with_filter(TargetFilter::Player(
                ControllerFilter::OtherThanEnchantedPlayer,
            ))
            .any_number()],
            Effect::DrawCards {
                player: PlayerRef::EachTargetPlayer,
                count: count(
                    ObjectFilter::permanent()
                        .subtype("Curse")
                        .with(Predicate::AttachedToPlayer(ControllerFilter::EnchantedPlayer)),
                ),
            },
        )
        .with_text("At the beginning of enchanted player's upkeep, any number of target players other than that player each draw cards equal to the number of Curses attached to that player."),
    )
}
