use crate::helpers::*;
use crate::ids::KALAIN_RECLUSIVE_PAINTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Kalain, Reclusive Painter: When Kalain enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Other creatures you control enter with an additional +1/+1 counter on them for each mana from a Treasure spent to cast them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KALAIN_RECLUSIVE_PAINTER,
        "Kalain, Reclusive Painter",
        "{B}{R}",
        &["Human", "Elf", "Bard"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("afr", token_ids::TREASURE), 1))
            .with_text("When Kalain enters, create a Treasure token."),
    )
    // Rules 614.1c / 122.6a / 601.2h: counted for each creature entering.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::creature().you_control().other(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Quantity {
            of: Objects::Affected,
            what: Quantity::ManaFromSourcesSpentToCast(
                ObjectFilter::permanent().subtype("Treasure"),
            ),
        },
        condition: None,
    }))
}
