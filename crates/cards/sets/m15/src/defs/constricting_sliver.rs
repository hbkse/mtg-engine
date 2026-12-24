use crate::ids::CONSTRICTING_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Constricting Sliver: Sliver creatures you control have "When this creature enters, you may exile target creature an opponent controls until this creature leaves the battlefield."
pub fn card() -> CardDefinition {
    CardDefinition::creature(CONSTRICTING_SLIVER, "Constricting Sliver", "{5}{W}", &["Sliver"], 3, 3)
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().subtype("Sliver").you_control(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::this_enters(),
                    vec![TargetSpec::creature().opponent_controls()],
                    Effect::Optional {
                        effect: Box::new(Effect::Exile {
                            what: Objects::Target(0),
                            until_source_leaves: true,
                        }),
                    },
                )
                .with_text("When this creature enters, you may exile target creature an opponent controls until this creature leaves the battlefield."),
            ),
        }))
}
