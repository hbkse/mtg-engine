use crate::helpers::*;
use crate::ids::BAYEK_OF_SIWA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Bayek of Siwa: Double strike
// During your turn, other historic creatures you control have double strike.
// Disguise {1}{R}{W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BAYEK_OF_SIWA,
        "Bayek of Siwa",
        "{3}{R}{W}",
        &["Human", "Assassin"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: creatures_you_control().historic().other(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
    .with_ability(Ability::disguise("{1}{R}{W}"))
}
