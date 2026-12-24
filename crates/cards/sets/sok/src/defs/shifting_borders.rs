use crate::ids::SHIFTING_BORDERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Shifting Borders: Exchange control of two target lands.
// Splice onto Arcane {3}{U} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHIFTING_BORDERS, "Shifting Borders", "{3}{U}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane("{3}{U}"))
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land)),
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .different_from_target(0),
            ],
            Effect::ExchangeControl {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
}
