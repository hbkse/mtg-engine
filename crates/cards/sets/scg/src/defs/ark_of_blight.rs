use crate::helpers::*;
use crate::ids::ARK_OF_BLIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ark of Blight: {3}, {T}, Sacrifice this artifact: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARK_OF_BLIGHT, "Ark of Blight", "{2}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{3}, {T}, Sacrifice this artifact: Destroy target land."),
    )
}
