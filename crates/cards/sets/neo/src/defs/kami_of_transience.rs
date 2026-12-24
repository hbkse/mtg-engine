use crate::helpers::*;
use crate::ids::KAMI_OF_TRANSIENCE;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Kami of Transience: Trample
// Whenever you cast an enchantment spell, put a +1/+1 counter on this creature.
// At the beginning of each end step, if an enchantment was put into your graveyard from the battlefield this turn, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_TRANSIENCE,
        "Kami of Transience",
        "{1}{G}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Enchantment)),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you cast an enchantment spell, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::step_begins(Step::End, Who::Any),
            Some(Condition::happened_this_turn(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Graveyard)
                    .object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Enchantment)
                            .you_own(),
                    ),
            )),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            },
        )
        .with_text("At the beginning of each end step, if an enchantment was put into your graveyard from the battlefield this turn, you may return this card from your graveyard to your hand."),
    )
}
