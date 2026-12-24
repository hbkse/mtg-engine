use crate::helpers::*;
use crate::ids::MASK_OF_IMMOLATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mask of Immolation: When this Equipment enters, create a 1/1 red Elemental creature token, then attach this Equipment to it.
// Equipped creature has "Sacrifice this creature: It deals 1 damage to any target."
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MASK_OF_IMMOLATION, "Mask of Immolation", "{1}{R}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("m20", token_ids::ELEMENTAL_1_1_RED), 1).named("created"),
                    Effect::Attach {
                        what: Objects::This,
                        to: Objects::named("created"),
                    },
                ]),
            )
            .with_text("When this Equipment enters, create a 1/1 red Elemental creature token, then attach this Equipment to it."),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::SacrificeThis],
                    vec![TargetSpec::any_target()],
                    Effect::damage(1, 0),
                )
                .with_text("Sacrifice this creature: It deals 1 damage to any target."),
            ),
        }))
}
