use crate::helpers::*;
use crate::ids::SAGES_NOULITHS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sage's Nouliths: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature gets +1/+0, has "Whenever this creature attacks, untap target attacking creature," and is a Cleric in addition to its other types.
// Hagneia — Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SAGES_NOULITHS, "Sage's Nouliths", "{1}{U}", "{3}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                    Effect::Untap(Objects::Target(0)),
                )
                .with_text("Whenever this creature attacks, untap target attacking creature"),
            ),
        }))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Cleric"]),
            ..Default::default()
        }))
}
