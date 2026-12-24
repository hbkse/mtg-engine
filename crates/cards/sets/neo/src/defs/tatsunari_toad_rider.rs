use crate::helpers::*;
use crate::ids::TATSUNARI_TOAD_RIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tatsunari, Toad Rider: Whenever you cast an enchantment spell, if you don't control a creature named Keimi, create Keimi, a legendary 3/3 black and green Frog creature token with "Whenever you cast an enchantment spell, each opponent loses 1 life and you gain 1 life."
// {1}{G/U}: Tatsunari and target Frog you control can't be blocked this turn except by creatures with flying or reach.
pub fn card() -> CardDefinition {
    let unblockable_except = || {
        Restriction::CantBeBlockedBy(
            ObjectFilter::creature()
                .without_keyword(Keyword::Flying)
                .without_keyword(Keyword::Reach),
        )
    };
    CardDefinition::creature(
        TATSUNARI_TOAD_RIDER,
        "Tatsunari, Toad Rider",
        "{2}{B}",
        &["Human", "Ninja"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Enchantment),
            ),
            Condition::Not(Box::new(you_control_one(
                ObjectFilter::creature().named("Keimi").you_control(),
            ))),
            vec![],
            Effect::create_tokens(token("neo", token_ids::KEIMI), 1),
        )
        .with_text("Whenever you cast an enchantment spell, if you don't control a creature named Keimi, create Keimi, a legendary 3/3 black and green Frog creature token with \"Whenever you cast an enchantment spell, each opponent loses 1 life and you gain 1 life.\""),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{1}{G/U}"))],
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Frog").you_control(),
            )],
            Effect::seq(vec![
                // Rule 509.1b.
                Effect::restrict(Objects::This, unblockable_except()),
                Effect::restrict(Objects::Target(0), unblockable_except()),
            ]),
        )
        .with_text("{1}{G/U}: Tatsunari and target Frog you control can't be blocked this turn except by creatures with flying or reach."),
    )
}
