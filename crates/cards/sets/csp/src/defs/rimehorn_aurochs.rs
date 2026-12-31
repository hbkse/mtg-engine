use crate::helpers::*;
use crate::ids::RIMEHORN_AUROCHS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rimehorn Aurochs: Trample
// Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking Aurochs.
// {2}{S}: Target creature blocks target creature this turn if able. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIMEHORN_AUROCHS,
        "Rimehorn Aurochs",
        "{4}{G}",
        &["Aurochs"],
        3,
        3,
    )
    .with_supertype(Supertype::Snow)
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        // Rule 608.2h: the number is counted as the ability resolves.
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: count(
                ObjectFilter::permanent()
                    .subtype("Aurochs")
                    .attacking()
                    .other(),
            ),
            toughness: Amount::Fixed(0),
        })
        .with_text("Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking Aurochs."),
    )
    .with_ability(
        // Rule 509.1c: the first target must block the second, if able.
        Ability::activated(
            vec![mana("{2}{S}")],
            vec![
                TargetSpec::object(ObjectFilter::creature()),
                TargetSpec::object(ObjectFilter::creature()).separate_word(),
            ],
            Effect::must_block(Objects::Target(0), Objects::TargetAsChosen(1)),
        )
        .with_text("{2}{S}: Target creature blocks target creature this turn if able."),
    )
}
