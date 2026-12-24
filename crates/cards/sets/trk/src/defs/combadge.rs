use crate::helpers::*;
use crate::ids::COMBADGE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Combadge: When you cast this spell, copy it. (The copy becomes a token.)
// Equipped creature has "Whenever this creature attacks while you control another creature with a Communicator attached to it, this creature can't be blocked this turn."
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(COMBADGE, "Combadge", "{3}", "{2}")
        .with_subtypes(&["Communicator", "Equipment"])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::copy_spell(Objects::Triggering),
            )
            .with_text("When you cast this spell, copy it. (The copy becomes a token.)"),
        )
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::While {
                        trigger: Box::new(Trigger::this_attacks()),
                        condition: one_exists(
                            creatures_you_control()
                                .other()
                                .has_attached(ObjectFilter::permanent().subtype("Communicator")),
                        ),
                    },
                    vec![],
                    Effect::restrict(
                        mtg_engine_core::effect::Objects::This,
                        Restriction::CantBeBlocked,
                    ),
                )
                .with_text("Whenever this creature attacks while you control another creature with a Communicator attached to it, this creature can't be blocked this turn."),
            ),
        }))
}
