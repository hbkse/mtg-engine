use crate::helpers::*;
use crate::ids::ANIM_PAKAL_THOUSANDTH_MOON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Anim Pakal, Thousandth Moon: Whenever you attack with one or more non-Gnome creatures, put a +1/+1 counter on Anim Pakal, then create X 1/1 colorless Gnome artifact creature tokens that are tapped and attacking, where X is the number of +1/+1 counters on Anim Pakal.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANIM_PAKAL_THOUSANDTH_MOON,
        "Anim Pakal, Thousandth Moon",
        "{1}{R}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack_with(Who::You, ObjectFilter::creature().not_subtype("Gnome"), 1),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("lci", token_ids::GNOME),
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    },
                )
                .tokens_tapped().named("created"),
                Effect::PutIntoCombatAttacking(Objects::named("created")),
            ]),
        )
        .with_text("Whenever you attack with one or more non-Gnome creatures, put a +1/+1 counter on Anim Pakal, then create X 1/1 colorless Gnome artifact creature tokens that are tapped and attacking, where X is the number of +1/+1 counters on Anim Pakal."),
    )
}
