use crate::ids::INAME_LIFE_ASPECT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Iname, Life Aspect: When Iname dies, you may exile it. If you do, return any number of target Spirit cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INAME_LIFE_ASPECT, "Iname, Life Aspect", "{4}{G}{G}", &["Spirit"], 4, 4)
.legendary()
.with_ability(Ability::triggered(Trigger::this_dies(), vec![TargetSpec::object(ObjectFilter::card_in_graveyard().subtype("Spirit").you_own()).any_number()],
    Effect::Optional { effect: Box::new(Effect::seq(vec![
        Effect::exile(Objects::This),
        // "If you do": it was exiled by this resolution.
        Effect::when(Condition::AmountAtLeast { amount: Amount::CountEvents { event: EventFilter::new(EventKind::ZoneChange).to(FilterZone::Exile), window: Window::ThisResolution }, n: 1 },
            Effect::ReturnToHand(Objects::EachTarget)),
    ])) }).with_text("When Iname dies, you may exile it. If you do, return any number of target Spirit cards from your graveyard to your hand."))
}
