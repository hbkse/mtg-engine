use crate::helpers::*;
use crate::ids::DESCENDANT_OF_KIYOMARO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Descendant of Kiyomaro: As long as you have more cards in hand than each opponent, this creature gets +1/+2 and has "Whenever this creature deals combat damage, you gain 3 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESCENDANT_OF_KIYOMARO,
        "Descendant of Kiyomaro",
        "{1}{W}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_ability(self_static(
        more_cards_in_hand(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(self_static(
        more_cards_in_hand(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::deals_damage(
                        ObjectFilter::attached_self(),
                        Some(true),
                        DamageRecipient::Anything,
                    ),
                    vec![],
                    Effect::gain_life(3),
                )
                .with_text("Whenever this creature deals combat damage, you gain 3 life."),
            ),
        },
    ))
}
