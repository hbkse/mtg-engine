use crate::helpers::*;
use crate::ids::ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Arlinn Kord: +1: Until end of turn, up to one target creature gets +2/+2 and gains vigilance and haste.
// 0: Create a 2/2 green Wolf creature token. Transform Arlinn Kord.
// // Arlinn, Embraced by the Moon: +1: Creatures you control get +1/+1 and gain trample until end of turn.
// −1: Arlinn deals 3 damage to any target. Transform Arlinn.
// −6: You get an emblem with "Creatures you control have haste and '{T}: This creature deals damage equal to its power to any target.'"
pub fn card() -> CardDefinition {
    let emblem_text = "−6: You get an emblem with \"Creatures you control have haste and '{T}: This creature deals damage equal to its power to any target.'\"";
    // The back face prints no loyalty (it keeps the counters, rule 701.27f).
    let mut back = CardDefinition::planeswalker(
        ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON,
        "Arlinn, Embraced by the Moon",
        "",
        "Arlinn",
        3,
    );
    back.loyalty = None;
    let back = back;
    CardDefinition::planeswalker(
        ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON,
        "Arlinn Kord",
        "{2}{R}{G}",
        "Arlinn",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().up_to(Amount::Fixed(1))],
            Effect::seq(vec![
                Effect::pump(0, 2, 2),
                Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("+1: Until end of turn, up to one target creature gets +2/+2 and gains vigilance and haste."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("soi", token_ids::WOLF_2_2_GREEN), 1),
                Effect::Transform(Objects::This),
            ]),
        )
        .with_text("0: Create a 2/2 green Wolf creature token. Transform Arlinn Kord."),
    )
    .with_back_face(
        back.legendary()
        .with_color_indicator(&[Color::Red, Color::Green])
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Matching(creatures_you_control()),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(1),
                    },
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Trample,
                    ),
                ]),
            )
            .with_text("+1: Creatures you control get +1/+1 and gain trample until end of turn."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![TargetSpec::any_target()],
                Effect::seq(vec![Effect::damage(3, 0), Effect::Transform(Objects::This)]),
            )
            .with_text("−1: Arlinn deals 3 damage to any target. Transform Arlinn."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![
                        Ability::Static(StaticAbility::GrantAbility {
                            filter: creatures_you_control(),
                            ability: Box::new(Ability::Keyword(Keyword::Haste)),
                        }),
                        Ability::Static(StaticAbility::GrantAbility {
                            filter: creatures_you_control(),
                            ability: Box::new(
                                Ability::activated(
                                    vec![mtg_engine_core::ability::Cost::Tap],
                                    vec![TargetSpec::any_target()],
                                    Effect::DealDamage {
                                        from: Objects::This,
                                        to: DamageTo::Target(0),
                                        amount: Amount::Quantity {
                                            of: Objects::This,
                                            what: Quantity::Power,
                                        },
                                    },
                                )
                                .with_text("{T}: This creature deals damage equal to its power to any target."),
                            ),
                        }),
                    ],
                },
            )
            .with_text(emblem_text),
        ),
    )
}
