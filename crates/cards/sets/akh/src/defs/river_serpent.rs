use crate::helpers::*;
use crate::ids::RIVER_SERPENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// River Serpent: This creature can't attack unless there are five or more cards in your graveyard.
// Cycling {U} ({U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIVER_SERPENT, "River Serpent", "{5}{U}", &["Serpent"], 5, 5)
        .with_ability(self_static(
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_graveyard().you_own()),
                n: 5,
            })),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttack,
            },
        ))
        .with_ability(Ability::cycling("{U}"))
}
