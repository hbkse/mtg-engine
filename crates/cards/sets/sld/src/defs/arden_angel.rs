use crate::ids::ARDEN_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Arden Angel: Flying
// At the beginning of your upkeep, if Arden Angel is in your graveyard, roll a four-sided die. If the result is 1, return Arden Angel from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARDEN_ANGEL, "Arden Angel", "{4}{W}{W}", &["Angel"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // Rules 113.6b, 603.4: it works from the graveyard, checked
            // again as it resolves.
            Ability::triggered_from_graveyard(
                Trigger::your_upkeep(),
                Some(Condition::this_card_in_your_graveyard()),
                vec![],
                Effect::roll_die(4, vec![(1, 1, Effect::put_onto_battlefield(Objects::This))]),
            )
            .with_text("At the beginning of your upkeep, if Arden Angel is in your graveyard, roll a four-sided die. If the result is 1, return Arden Angel from your graveyard to the battlefield."),
        )
}
