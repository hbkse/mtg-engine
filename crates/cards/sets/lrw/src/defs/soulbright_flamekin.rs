use crate::ids::SOULBRIGHT_FLAMEKIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Soulbright Flamekin: {2}: Target creature gains trample until end of turn. If this is the third time this ability has resolved this turn, you may add {R}{R}{R}{R}{R}{R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULBRIGHT_FLAMEKIN,
        "Soulbright Flamekin",
        "{1}{R}",
        &["Elemental", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(
                mtg_engine_core::mana::ManaCost::parse("{2}").unwrap(),
            )],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 3,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::produce(ManaProduce::Fixed(vec![
                            ManaType::Red;
                            8
                        ]))),
                    },
                ),
            ]),
        )
        .with_text("{2}: Target creature gains trample until end of turn. If this is the third time this ability has resolved this turn, you may add {R}{R}{R}{R}{R}{R}{R}{R}."),
    )
}
