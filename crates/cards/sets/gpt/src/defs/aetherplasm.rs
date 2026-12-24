use crate::ids::AETHERPLASM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Aetherplasm: Whenever this creature blocks a creature, you may return this creature to its owner's hand. If you do, you may put a creature card from your hand onto the battlefield blocking that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHERPLASM,
        "Aetherplasm",
        "{2}{U}{U}",
        &["Illusion"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            // Rule 509.3b.
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: None,
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ReturnToHand(Objects::This),
                    // "If you do": nested inside the first choice. It may put
                    // itself back (it is in the hand now).
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::ChooseCards {
                                chooser: PlayerRef::Controller,
                                from: CardSource::HandOf(PlayerRef::Controller),
                                filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                                min: 1,
                                max: 1,
                                destination: CardDestination::Battlefield,
                                rest: RestDestination::Stay,
                                together: vec![],
                            }.named("taken"),
                            // Rule 509.4: it never "blocked".
                            Effect::PutIntoCombatBlocking {
                                what: Objects::named("taken"),
                                attacker: Objects::Triggering,
                            },
                        ])),
                    },
                ])),
            },
        )
        .with_text("Whenever this creature blocks a creature, you may return this creature to its owner's hand. If you do, you may put a creature card from your hand onto the battlefield blocking that creature."),
    )
}
