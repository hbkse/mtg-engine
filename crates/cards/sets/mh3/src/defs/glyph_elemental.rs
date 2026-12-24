use crate::helpers::*;
use crate::ids::GLYPH_ELEMENTAL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Glyph Elemental: Bestow {1}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Landfall — Whenever a land you control enters, put a +1/+1 counter on this permanent.
// Enchanted creature gets +1/+1 for each +1/+1 counter on this Aura.
pub fn card() -> CardDefinition {
    let counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(
        GLYPH_ELEMENTAL,
        "Glyph Elemental",
        "{1}{W}",
        &["Elemental"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .bestow("{1}{W}")
    .with_ability(
        Ability::triggered(landfall(), vec![], plus_one_counter(Objects::This)).with_text(
            "Landfall — Whenever a land you control enters, put a +1/+1 counter on this permanent.",
        ),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: counters(),
        toughness: counters(),
    }))
}
