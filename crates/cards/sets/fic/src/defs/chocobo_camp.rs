use crate::helpers::*;
use crate::ids::CHOCOBO_CAMP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Chocobo Camp: This land enters tapped unless you control a legendary creature.
// {T}: Add {G}. When you next cast a Bird creature spell this turn, it enters with an additional +1/+1 counter on it.
// {2}{G}{G}, {T}: Create a 2/2 green Bird creature token with "Whenever a land you control enters, this token gets +1/+0 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::land(CHOCOBO_CAMP, "Chocobo Camp")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::creature().supertype(Supertype::Legendary),
        )))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::add_mana(ManaType::Green),
                // Rule 603.7a: a delayed triggered ability.
                Effect::Delayed {
                    at: DelayedAt::YouNextCast(
                        ObjectFilter::spell()
                            .with_type(CardType::Creature)
                            .subtype("Bird"),
                    ),
                    effect: Box::new(Effect::gain_ability(
                        Objects::Triggering,
                        Ability::Static(StaticAbility::EntersWithCounters {
                            filter: ObjectFilter::attached_self(),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(1),
                            condition: None,
                        }),
                    )),
                    targets: vec![],
                    this_turn: true,
                },
            ]),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}{G}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("fic", token_ids::BIRD_2_2_GREEN), 1),
            )
            .with_text("{2}{G}{G}, {T}: Create a 2/2 green Bird creature token with \"Whenever a land you control enters, this token gets +1/+0 until end of turn.\""),
        )
}
