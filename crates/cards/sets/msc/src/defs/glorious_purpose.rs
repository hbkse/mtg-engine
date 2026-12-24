use crate::helpers::*;
use crate::ids::GLORIOUS_PURPOSE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Glorious Purpose: Whenever a creature you control connives, put a +1/+1 counter on that creature and a plan counter on this enchantment.
// When the sixth plan counter is put on this enchantment, sacrifice it. If you do, exile the top four cards of your library. You may cast any number of spells from among them without paying their mana costs. Put the rest into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GLORIOUS_PURPOSE, "Glorious Purpose", "{1}{U}").with_subtypes(&["Plan"])
.with_ability(Ability::triggered(
    Trigger::On(EventFilter::new(EventKind::Connived).object(creatures_you_control())),
    vec![],
    Effect::seq(vec![plus_one_counter(Objects::Triggering), put_counters(Objects::This, named("plan"), 1)]),
).with_text("Whenever a creature you control connives, put a +1/+1 counter on that creature and a plan counter on this enchantment."))
.with_ability(Ability::triggered(
    Trigger::nth_counter_put(ObjectFilter::attached_self(), named("plan"), 6),
    vec![],
    Effect::seq(vec![
        Effect::sacrifice(Objects::This),
        Effect::when(Condition::YouSacrificedThisWay, Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(4)) }).named("exiled"),
            // Rule 608.2g: cast while this resolves.
            Effect::cast_any_number(Objects::named("exiled"), true),
            // The rest: those still in exile.
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::card_in_exile().among(Objects::named("exiled")))),
        ])),
    ]),
).with_text("When the sixth plan counter is put on this enchantment, sacrifice it. If you do, exile the top four cards of your library. You may cast any number of spells from among them without paying their mana costs. Put the rest into your hand."))
}
