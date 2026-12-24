use crate::helpers::*;
use crate::ids::EVERFLAME_EIDOLON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Everflame Eidolon: Bestow {2}{R} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// {R}: This creature gets +1/+0 until end of turn. If it's an Aura, enchanted creature gets +1/+0 until end of turn instead.
// Enchanted creature gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EVERFLAME_EIDOLON, "Everflame Eidolon", "{1}{R}", &["Spirit"], 1, 1)
        .also_type(CardType::Enchantment)
        .bestow("{2}{R}")
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![],
                Effect::if_else(
                    // Rule 702.103b: a bestowed permanent is an Aura.
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().subtype("Aura"),
                    },
                    Effect::Pump {
                        what: Objects::Attached,
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(0),
                    },
                    Effect::pump_self(1, 0),
                ),
            )
            .with_text("{R}: This creature gets +1/+0 until end of turn. If it's an Aura, enchanted creature gets +1/+0 until end of turn instead."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
