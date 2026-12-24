use crate::helpers::*;
use crate::ids::SINISTER_CRYOLOGIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sinister Cryologist: When this creature enters, target creature an opponent controls gets -3/-0 until end of turn.
// Warp {U} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SINISTER_CRYOLOGIST,
        "Sinister Cryologist",
        "{2}{U}",
        &["Jellyfish", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::pump(0, -3, 0),
        )
        .with_text("When this creature enters, target creature an opponent controls gets -3/-0 until end of turn."),
    )
    .with_ability(Ability::warp("{U}"))
}
