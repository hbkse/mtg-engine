use crate::helpers::*;
use crate::ids::SHAMAN_OF_FORGOTTEN_WAYS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::*;

// Shaman of Forgotten Ways: {T}: Add two mana in any combination of colors. Spend this mana only to cast creature spells.
// Formidable — {9}{G}{G}, {T}: Each player's life total becomes the number of creatures they control. Activate only if creatures you control have total power 8 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHAMAN_OF_FORGOTTEN_WAYS, "Shaman of Forgotten Ways", "{2}{G}", &["Human", "Shaman"], 2, 3)
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::ProduceMana {
            mana: ManaProduce::any_combination(Amount::Fixed(2)),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
    .with_ability(Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
        amount: Amount::Aggregate { over: Objects::Matching(creatures_you_control()), what: Aggregate::TotalPower },
        n: 8,
    }),
            ..ActivatedAbility::new(vec![mana("{9}{G}{G}"), Cost::Tap], vec![], Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::SetLifeTotal {
                    player: PlayerRef::ThatPlayer,
                    amount: count(ObjectFilter::creature().controlled_by_that_player()),
                }),
            })
        })
        .with_text("Formidable — {9}{G}{G}, {T}: Each player's life total becomes the number of creatures they control. Activate only if creatures you control have total power 8 or greater."))
}
