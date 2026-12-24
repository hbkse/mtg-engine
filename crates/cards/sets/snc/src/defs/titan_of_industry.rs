use crate::helpers::*;
use crate::ids::TITAN_OF_INDUSTRY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Titan of Industry: Reach, trample
// When this creature enters, choose two —
// • Destroy target artifact or enchantment.
// • Target player gains 5 life.
// • Create a 4/4 green Rhino Warrior creature token.
// • Put a shield counter on a creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TITAN_OF_INDUSTRY,
        "Titan of Industry",
        "{4}{G}{G}{G}",
        &["Elemental"],
        7,
        7,
    )
    .with_keywords(&[Reach, Trample])
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::this_enters(),
            None,
            2,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .any_type(&[CardType::Artifact, CardType::Enchantment]),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::GainLife {
                        player: PlayerRef::Target(0),
                        amount: Amount::Fixed(5),
                    },
                ),
                (
                    vec![],
                    Effect::create_tokens(token("snc", token_ids::RHINO_WARRIOR), 1),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                            .named("chosen"),
                        put_counters(Objects::named("chosen"), CounterKind::shield(), 1),
                    ]),
                ),
            ],
        )
        .with_text("When this creature enters, choose two —"),
    )
}
