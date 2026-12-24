use crate::helpers::*;
use crate::ids::MIGHTFORM_HARMONIZER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mightform Harmonizer: Landfall — Whenever a land you control enters, double the power of target creature you control until end of turn.
// Warp {2}{G} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIGHTFORM_HARMONIZER,
        "Mightform Harmonizer",
        "{2}{G}{G}",
        &["Insect", "Druid"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::creature().you_control()],
            Effect::double_power(Objects::Target(0)),
        )
        .with_text("Landfall — Whenever a land you control enters, double the power of target creature you control until end of turn."),
    )
    .with_ability(Ability::warp("{2}{G}"))
}
