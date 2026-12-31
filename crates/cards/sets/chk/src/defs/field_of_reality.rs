use crate::helpers::*;
use crate::ids::FIELD_OF_REALITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Field of Reality: Enchant creature
// Enchanted creature can't be blocked by Spirits.
// {1}{U}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FIELD_OF_REALITY,
        "Field of Reality",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::permanent().subtype("Spirit")),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{1}{U}: Return this Aura to its owner's hand."),
    )
}
