use crate::helpers::*;
use crate::ids::BONEYARD_LURKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boneyard Lurker: Mutate {2}{B/G}{B/G} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Whenever this creature mutates, return target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONEYARD_LURKER,
        "Boneyard Lurker",
        "{2}{B}{G}",
        &["Nightmare", "Beast"],
        4,
        4,
    )
    .mutate("{2}{B/G}{B/G}")
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever this creature mutates, return target permanent card from your graveyard to your hand."),
    )
}
