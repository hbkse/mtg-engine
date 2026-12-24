use crate::helpers::*;
use crate::ids::THE_WANDERING_EMPEROR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Wandering Emperor: Flash
// As long as The Wandering Emperor entered this turn, you may activate her loyalty abilities any time you could cast an instant.
// +1: Put a +1/+1 counter on up to one target creature. It gains first strike until end of turn.
// −1: Create a 2/2 white Samurai creature token with vigilance.
// −2: Exile target tapped creature. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        THE_WANDERING_EMPEROR,
        "The Wandering Emperor",
        "{2}{W}{W}",
        "",
        3,
    )
    // No planeswalker type: the card has no subtype at all.
    .with_subtypes(&[])
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().entered_zone_this_turn(),
        },
        StaticAbility::LoyaltyAbilitiesAtInstantSpeed {
            filter: ObjectFilter::attached_self(),
        },
    ))
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            ]),
        )
        .with_text("+1: Put a +1/+1 counter on up to one target creature. It gains first strike until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![],
            Effect::create_tokens(token("neo", token_ids::SAMURAI_2_2_WHITE_VIGILANCE), 1),
        )
        .with_text("−1: Create a 2/2 white Samurai creature token with vigilance."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::gain_life(2),
            ]),
        )
        .with_text("−2: Exile target tapped creature. You gain 2 life."),
    )
}
