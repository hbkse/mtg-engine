use crate::helpers::*;
use crate::ids::MOURNWILLOW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mournwillow: Haste
// Delirium — When this creature enters, if there are four or more card types among cards in your graveyard, creatures with power 2 or less can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOURNWILLOW, "Mournwillow", "{1}{B}{G}", &["Plant", "Skeleton"], 3, 2)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                delirium(),
                vec![],
                // Rule 611.2c: a rules change, covering every creature this turn.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::creature().max_power(2),
                    restriction: Restriction::CantBlock,
                })]),
            )
            .with_text("Delirium — When this creature enters, if there are four or more card types among cards in your graveyard, creatures with power 2 or less can't block this turn."),
        )
}
