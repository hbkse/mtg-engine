use crate::helpers::*;
use crate::ids::GOR_MULDRAK_AMPHINOLOGIST;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gor Muldrak, Amphinologist: You and permanents you control have protection from Salamanders.
// At the beginning of your end step, each player who controls the fewest creatures creates a 4/3 blue Salamander Warrior creature token.
pub fn card() -> CardDefinition {
    let from_salamanders =
        || Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).subtype("Salamander"));
    let yours = || count(creatures_you_control());
    let theirs = || count(opponents_creatures());
    let fewer = |a: Amount, b: Amount| Condition::AmountAtLeast {
        amount: Amount::Minus(Box::new(b), Box::new(a)),
        n: 1,
    };
    let salamander_for = |player| {
        Effect::create_tokens_for(
            player,
            token("cmr", token_ids::SALAMANDER_WARRIOR),
            Amount::Fixed(1),
        )
    };
    CardDefinition::creature(GOR_MULDRAK_AMPHINOLOGIST, "Gor Muldrak, Amphinologist", "{1}{G}{U}", &["Human", "Scout"], 3, 2)
    .legendary()
    // Rule 702.16k: a player with protection.
    .with_ability(Ability::Static(StaticAbility::you_have(from_salamanders())))
    .with_ability(have(
        ObjectFilter::permanent().you_control(),
        from_salamanders(),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            // Two players: whoever has fewer, or both; compared once, before
            // any token is created.
            Effect::if_else(
                fewer(yours(), theirs()),
                salamander_for(PlayerRef::Controller),
                Effect::if_else(
                    fewer(theirs(), yours()),
                    salamander_for(PlayerRef::EachOpponent),
                    salamander_for(PlayerRef::EachPlayer),
                ),
            ),
        )
        .with_text("At the beginning of your end step, each player who controls the fewest creatures creates a 4/3 blue Salamander Warrior creature token."),
    )
}
