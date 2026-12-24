use crate::helpers::*;
use crate::ids::HEARTHHULL_THE_WORLDSEED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hearthhull, the Worldseed: Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 2+ | {1}, {T}, Sacrifice a land: Draw two cards. You may play an additional land this turn.
// 8+ | Flying, vigilance, haste
// Whenever you sacrifice a land, each opponent loses 2 life.
pub fn card() -> CardDefinition {
    let lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::artifact(HEARTHHULL_THE_WORLDSEED, "Hearthhull, the Worldseed", "{1}{B}{R}{G}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_pt(6, 7)
        .with_ability(Ability::station())
        .station_symbol(
            2,
            vec![Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeMatching(lands())],
                vec![],
                Effect::seq(vec![
                    Effect::draw(2),
                    Effect::this_turn_only(StaticAbility::AdditionalLand),
                ]),
            )
            .with_text("{1}, {T}, Sacrifice a land: Draw two cards. You may play an additional land this turn.")],
            false,
        )
        .station_symbol(
            8,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::Keyword(Keyword::Vigilance),
                Ability::Keyword(Keyword::Haste),
                Ability::triggered(
                    Trigger::sacrificed(lands()),
                    vec![],
                    lose(2, PlayerRef::EachOpponent),
                )
                .with_text("Whenever you sacrifice a land, each opponent loses 2 life."),
            ],
            true,
        )
}
