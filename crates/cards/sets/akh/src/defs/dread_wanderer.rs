use crate::helpers::*;
use crate::ids::DREAD_WANDERER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dread Wanderer: This creature enters tapped.
// {2}{B}: Return this card from your graveyard to the battlefield. Activate only as a sorcery and only if you have one or fewer cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREAD_WANDERER, "Dread Wanderer", "{B}", &["Zombie", "Jackal"], 2, 1)
    .with_ability(Ability::enters_tapped())
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            from_graveyard: true,
            condition: Some(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_hand().you_own()),
                n: 2,
            }))),
            ..ActivatedAbility::new(
                vec![mana("{2}{B}")],
                vec![],
                Effect::put_onto_battlefield(Objects::This),
            )
        })
        .with_text("{2}{B}: Return this card from your graveyard to the battlefield. Activate only as a sorcery and only if you have one or fewer cards in hand."),
    )
}
