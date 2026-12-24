use crate::helpers::*;
use crate::ids::NICOL_BOLAS_GOD_PHARAOH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nicol Bolas, God-Pharaoh: +2: Target opponent exiles cards from the top of their library until they exile a nonland card. Until end of turn, you may cast that card without paying its mana cost.
// +1: Each opponent exiles two cards from their hand.
// −4: Nicol Bolas deals 7 damage to target opponent, creature an opponent controls, or planeswalker an opponent controls.
// −12: Exile each nonland permanent your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        NICOL_BOLAS_GOD_PHARAOH,
        "Nicol Bolas, God-Pharaoh",
        "{4}{U}{B}{R}",
        "Bolas",
        7,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Target(0),
                    until: ExileUntil::Matching(
                        ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                    ),
                    with_source: false,
                }.named("exiled"),
                Effect::MayPlay {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .among(Objects::named("exiled"))
                            .not_type(CardType::Land),
                    ),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: true,
                    cast_only: true,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("+2: Target opponent exiles cards from the top of their library until they exile a nonland card. Until end of turn, you may cast that card without paying its mana cost."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::ThatPlayer,
                        ObjectFilter::card_in_hand().controlled_by(ControllerFilter::ThatPlayer),
                        2,
                    ).named("chosen"),
                    Effect::exile(Objects::named("chosen")),
                ])),
            },
        )
        .with_text("+1: Each opponent exiles two cards from their hand."),
    )
    .with_ability(
        Ability::loyalty(
            -4,
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(opponents_creature()),
                TargetFilter::Object(planeswalker().opponent_controls()),
            ]))],
            Effect::damage(7, 0),
        )
        .with_text("−4: Nicol Bolas deals 7 damage to target opponent, creature an opponent controls, or planeswalker an opponent controls."),
    )
    .with_ability(
        Ability::loyalty(
            -12,
            vec![],
            Effect::exile(Objects::Matching(nonland_permanent().opponent_controls())),
        )
        .with_text("−12: Exile each nonland permanent your opponents control."),
    )
}
