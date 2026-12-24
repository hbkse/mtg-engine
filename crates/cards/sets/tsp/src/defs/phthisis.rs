use crate::ids::PHTHISIS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Phthisis: Destroy target creature. Its controller loses life equal to its power plus its toughness.
// Suspend 5—{1}{B} (Rather than cast this card from your hand, you may pay {1}{B} and exile it with five time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    let quantity = |what: Quantity| Amount::Quantity {
        of: Objects::Target(0),
        what,
    };
    CardDefinition::sorcery(PHTHISIS, "Phthisis", "{3}{B}{B}{B}{B}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::LoseLife {
                    player: PlayerRef::ControllerOfTarget(0),
                    amount: Amount::Minus(
                        Box::new(quantity(Quantity::Power)),
                        Box::new(Amount::Scaled(Box::new(quantity(Quantity::Toughness)), -1)),
                    ),
                },
            ]),
        )
        .suspend(5, "{1}{B}")
}
