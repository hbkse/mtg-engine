use crate::ids::SAMUT_THE_TESTED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Samut, the Tested: +1: Up to one target creature gains double strike until end of turn.
// −2: Samut deals 2 damage divided as you choose among one or two targets.
// −7: Search your library for up to two creature and/or planeswalker cards, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(SAMUT_THE_TESTED, "Samut, the Tested", "{2}{R}{G}", "Samut", 4)
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
        )
        .with_text("+1: Up to one target creature gains double strike until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::any_target().divided_among_at_most(2, 2)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_text("−2: Samut deals 2 damage divided as you choose among one or two targets."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().any_type(&[CardType::Creature, CardType::Planeswalker]),
                2,
                CardDestination::Battlefield,
            ),
        )
        .with_text("−7: Search your library for up to two creature and/or planeswalker cards, put them onto the battlefield, then shuffle."),
    )
}
