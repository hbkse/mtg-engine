use crate::helpers::*;
use crate::ids::GROUNDLING_POUNCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Groundling Pouncer: {G/U}: This creature gets +1/+3 and gains flying until end of turn. Activate only once each turn and only if an opponent controls a creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GROUNDLING_POUNCER, "Groundling Pouncer", "{1}{G/U}", &["Faerie"], 2, 1)
        .with_ability(
            Ability::Activated(ActivatedAbility {
                once_per_turn: true,
                // Only as it's activated (602.5b / 602.1b).
                condition: Some(Condition::AmountAtLeast {
                    amount: count(opponents_creature().with_keyword(Keyword::Flying)),
                    n: 1,
                }),
                ..ActivatedAbility::new(
                    vec![mana("{G/U}")],
                    vec![],
                    Effect::seq(vec![
                        Effect::Pump {
                            what: Objects::This,
                            power: Amount::Fixed(1),
                            toughness: Amount::Fixed(3),
                        },
                        Effect::gain_keyword(Objects::This, Keyword::Flying),
                    ]),
                )
            })
            .with_text("{G/U}: This creature gets +1/+3 and gains flying until end of turn. Activate only once each turn and only if an opponent controls a creature with flying."),
        )
}
