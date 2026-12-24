use crate::ids::TANUKI_TRANSPLANTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Tanuki Transplanter: Whenever this creature or equipped creature attacks, add an amount of {G} equal to its power. Until end of turn, you don't lose this mana as steps and phases end.
// Reconfigure {3} ({3}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TANUKI_TRANSPLANTER,
        "Tanuki Transplanter", "{3}{G}", &["Equipment", "Dog"], 2, 4)
    .also_type(CardType::Artifact)
    .with_ability(
        // "Its" is the attacker's power, as this resolves or as it last
        // existed on the battlefield (ruling).
        Ability::triggered(
            Trigger::attacks(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::attached(),
            ])),
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::ChoiceCounted {
                    options: vec![ManaType::Green],
                    count: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                },
                restriction: None,
                rider: None,
                persistent: true,
            },
        )
        .with_text("Whenever this creature or equipped creature attacks, add an amount of {G} equal to its power. Until end of turn, you don't lose this mana as steps and phases end."),
    )
    .with_reconfigure("{3}")
}
