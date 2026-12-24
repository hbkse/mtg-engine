use crate::helpers::*;
use crate::ids::ATARKA_PUMMELER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Atarka Pummeler: Formidable — {3}{R}{R}: Creatures you control gain menace until end of turn. Activate only if creatures you control have total power 8 or greater. (They can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ATARKA_PUMMELER, "Atarka Pummeler", "{4}{R}", &["Ogre", "Warrior"], 4, 5)
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
        amount: Amount::Aggregate { over: Objects::Matching(creatures_you_control()), what: Aggregate::TotalPower },
        n: 8,
    }),
            ..ActivatedAbility::new(
                vec![mana("{3}{R}{R}")],
                vec![],
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Menace),
            )
        })
        .with_text("Formidable — {3}{R}{R}: Creatures you control gain menace until end of turn. Activate only if creatures you control have total power 8 or greater."),
    )
}
