use crate::helpers::*;
use crate::ids::SPIT_FLAME;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spit Flame: Spit Flame deals 4 damage to target creature.
// Whenever a Dragon you control enters, you may pay {R}. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPIT_FLAME, "Spit Flame", "{2}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0))
        .with_ability(
            // Rule 113.6j: it triggers only while this card is in the graveyard.
            Ability::triggered_from_graveyard(
                Trigger::enters(ObjectFilter::permanent().subtype("Dragon").you_control()),
                None,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{R}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("Whenever a Dragon you control enters, you may pay {R}. If you do, return this card from your graveyard to your hand."),
        )
}
