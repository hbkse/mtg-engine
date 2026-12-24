use crate::ids::PERMEATING_MASS;
use mtg_engine_core::ability::{Ability, CopyExceptions, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Permeating Mass: Whenever this creature deals combat damage to a creature, that creature becomes a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PERMEATING_MASS, "Permeating Mass", "{G}", &["Spirit"], 1, 3)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Creature,
                ),
                vec![],
                Effect::BecomeCopy {
                    what: Objects::Triggering,
                    of: Objects::This,
                    except: CopyExceptions::default(),
                    keep_this_ability: false,
                    until_end_of_turn: false,
                },
            )
            .with_text("Whenever this creature deals combat damage to a creature, that creature becomes a copy of this creature."),
        )
}
