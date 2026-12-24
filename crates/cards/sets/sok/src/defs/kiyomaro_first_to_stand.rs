use crate::helpers::*;
use crate::ids::KIYOMARO_FIRST_TO_STAND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;

// Kiyomaro, First to Stand: Kiyomaro's power and toughness are each equal to the number of cards in your hand.
// As long as you have four or more cards in hand, Kiyomaro has vigilance.
// Whenever Kiyomaro deals damage, if you have seven or more cards in hand, you gain 7 life.
pub fn card() -> CardDefinition {
    let hand = || count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::You));
    CardDefinition::creature(KIYOMARO_FIRST_TO_STAND, "Kiyomaro, First to Stand", "{3}{W}{W}", &["Spirit"], 0, 0)
.legendary().star_pt(true, true)
.with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: hand(),
            toughness: hand(),
        },
    ))
.with_ability(self_static(cards_in_hand_at_least(4), StaticAbility::GrantAbility { filter: ObjectFilter::attached_self(), ability: Box::new(Ability::Keyword(Keyword::Vigilance)) }))
.with_ability(Ability::triggered_if(Trigger::On(EventFilter::new(EventKind::SourceDealtDamage).source(ObjectFilter::attached_self())), cards_in_hand_at_least(7), vec![], Effect::gain_life(7)).with_text("Whenever Kiyomaro deals damage, if you have seven or more cards in hand, you gain 7 life."))
}
