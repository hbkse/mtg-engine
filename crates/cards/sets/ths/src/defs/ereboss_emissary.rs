use crate::ids::EREBOSS_EMISSARY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{
    CardDefinition,
    CardType::{self, Creature},
};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Erebos's Emissary: Bestow {5}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Discard a creature card: This creature gets +2/+2 until end of turn. If this permanent is an Aura, enchanted creature gets +2/+2 until end of turn instead.
// Enchanted creature gets +3/+3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EREBOSS_EMISSARY, "Erebos's Emissary", "{3}{B}", &["Snake"], 3, 3)
        .also_type(CardType::Enchantment)
        .bestow("{5}{B}")
        .with_ability(
            Ability::activated(
                vec![Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(Creature))],
                vec![],
                Effect::if_else(
                    // Rule 702.103b: a bestowed permanent is an Aura.
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().subtype("Aura"),
                    },
                    Effect::Pump {
                        what: Objects::Attached,
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(2),
                    },
                    Effect::pump_self(2, 2),
                ),
            )
            .with_text("Discard a creature card: This creature gets +2/+2 until end of turn. If this permanent is an Aura, enchanted creature gets +2/+2 until end of turn instead."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
}
