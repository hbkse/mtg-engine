use crate::helpers::*;
use crate::ids::DESPERATE_SENTRY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Desperate Sentry: When this creature dies, create a 3/2 colorless Eldrazi Horror creature token.
// Delirium — This creature gets +3/+0 as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESPERATE_SENTRY,
        "Desperate Sentry",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("emn", token_ids::ELDRAZI_HORROR),
            1,
        ))
        .with_text(
            "When this creature dies, create a 3/2 colorless Eldrazi Horror creature token.",
        ),
    )
    .with_ability(self_static(
        delirium(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
}
