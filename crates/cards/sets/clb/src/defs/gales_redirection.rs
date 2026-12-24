use crate::ids::GALES_REDIRECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, Quantity};
use mtg_engine_core::target::TargetSpec;

// Gale's Redirection: Exile target spell, then roll a d20 and add that spell's mana value.
// 1—14 | You may cast the exiled card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that spell.
// 15+ | You may cast the exiled card without paying its mana cost for as long as it remains exiled.
pub fn card() -> CardDefinition {
    let cast = |free, any_color| Effect::MayPlay {
        what: Objects::named("exiled"),
        choose: None,
        until: PlayUntil::WhileExiled,
        free,
        cast_only: true,
        terms: PlayTerms {
            any_color,
            ..Default::default()
        },
    };
    CardDefinition::instant(GALES_REDIRECTION, "Gale's Redirection", "{3}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            // Rules 202.3e / 608.2h: as it was on the stack, its X included.
            Effect::call_amount(
                "value",
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            ),
            Effect::exile(Objects::Target(0)).named("exiled"),
            // Rules 706.2 / 706.3a.
            Effect::roll_die(20, vec![(1, 14, cast(false, true))])
                .die_modifier(Amount::named("value"))
                .die_result_at_least(15, cast(true, false)),
        ]),
    )
}
