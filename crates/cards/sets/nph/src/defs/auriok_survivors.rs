use crate::ids::AURIOK_SURVIVORS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Auriok Survivors: When this creature enters, you may return target Equipment card from your graveyard to the battlefield. If you do, you may attach it to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURIOK_SURVIVORS,
        "Auriok Survivors",
        "{5}{W}",
        &["Human", "Soldier"],
        4,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .subtype("Equipment"),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
                    Effect::Optional {
                        effect: Box::new(Effect::Attach {
                            what: Objects::named("entered"),
                            to: Objects::Matching(ObjectFilter::attached_self()),
                        }),
                    },
                ])),
            },
        )
        .with_text("When this creature enters, you may return target Equipment card from your graveyard to the battlefield. If you do, you may attach it to this creature."),
    )
}
