use crate::helpers::*;
use crate::ids::LIGHTNING_SKELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Lightning Skelemental: Trample, haste
// Whenever this creature deals combat damage to a player, that player discards two cards.
// At the beginning of the end step, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIGHTNING_SKELEMENTAL, "Lightning Skelemental", "{B}{R}{R}", &["Elemental", "Skeleton"], 6, 1)
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            discard_for(2, PlayerRef::Triggering),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player discards two cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of the end step, sacrifice this creature."),
    )
}
