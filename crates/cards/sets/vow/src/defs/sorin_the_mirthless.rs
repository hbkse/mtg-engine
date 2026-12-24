use crate::helpers::*;
use crate::ids::SORIN_THE_MIRTHLESS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sorin the Mirthless: +1: Look at the top card of your library. You may reveal that card and put it into your hand. If you do, you lose life equal to its mana value.
// −2: Create a 2/3 black Vampire creature token with flying and lifelink.
// −7: Sorin deals 13 damage to any target. You gain 13 life.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        SORIN_THE_MIRTHLESS,
        "Sorin the Mirthless",
        "{2}{B}{B}",
        "Sorin",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(1),
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("taken"),
                        n: 1,
                    },
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Aggregate {
                            over: Objects::named("taken"),
                            what: Aggregate::TotalManaValue,
                        },
                    },
                ),
            ]),
        )
        .with_text("+1: Look at the top card of your library. You may reveal that card and put it into your hand. If you do, you lose life equal to its mana value."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(token("vow", token_ids::VAMPIRE_2_3_BLACK), 1),
        )
        .with_text("−2: Create a 2/3 black Vampire creature token with flying and lifelink."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage(13, 0), Effect::gain_life(13)]),
        )
        .with_text("−7: Sorin deals 13 damage to any target. You gain 13 life."),
    )
}
