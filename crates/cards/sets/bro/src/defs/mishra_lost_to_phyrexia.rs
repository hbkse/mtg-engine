use crate::helpers::*;
use crate::ids::{MISHRA_CLAIMED_BY_GIX, MISHRA_LOST_TO_PHYREXIA, PHYREXIAN_DRAGON_ENGINE};
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mishra, Lost to Phyrexia (the combined back face of Mishra, Claimed by
// Gix and Phyrexian Dragon Engine, rule 713.1):
// Whenever Mishra enters or attacks, choose three —
// • Target opponent discards two cards.
// • Mishra deals 3 damage to any target.
// • Destroy target artifact or planeswalker.
// • Creatures you control gain menace and trample until end of turn.
// • Creatures you don't control get -1/-1 until end of turn.
// • Create two tapped Powerstone tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISHRA_LOST_TO_PHYREXIA,
        "Mishra, Lost to Phyrexia",
        "",
        &["Phyrexian", "Artificer"],
        9,
        9,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .meld_back_face([MISHRA_CLAIMED_BY_GIX, PHYREXIAN_DRAGON_ENGINE])
    .with_color_indicator(&[Color::Black, Color::Red])
    .with_ability(
        // Rule 700.2d: three different modes.
        Ability::triggered_modal_choose(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            None,
            3,
            vec![
                (
                    vec![TargetSpec::opponent()],
                    Effect::Discard {
                        player: PlayerRef::Target(0),
                        count: Some(Amount::Fixed(2)),
                    },
                ),
                (vec![TargetSpec::any_target()], Effect::damage(3, 0)),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Planeswalker]),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Menace),
                        Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
                    ]),
                ),
                (
                    vec![],
                    Effect::Pump {
                        what: Objects::Matching(opponents_creatures()),
                        power: Amount::Fixed(-1),
                        toughness: Amount::Fixed(-1),
                    },
                ),
                (
                    vec![],
                    create_powerstones(2),
                ),
            ],
        )
        .with_text("Whenever Mishra enters or attacks, choose three —\n• Target opponent discards two cards.\n• Mishra deals 3 damage to any target.\n• Destroy target artifact or planeswalker.\n• Creatures you control gain menace and trample until end of turn.\n• Creatures you don't control get -1/-1 until end of turn.\n• Create two tapped Powerstone tokens."),
    )
}
