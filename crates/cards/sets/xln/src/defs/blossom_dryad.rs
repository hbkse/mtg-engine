use crate::ids::BLOSSOM_DRYAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blossom Dryad: {T}: Untap target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOSSOM_DRYAD, "Blossom Dryad", "{2}{G}", &["Dryad"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("{T}: Untap target land."),
        )
}
