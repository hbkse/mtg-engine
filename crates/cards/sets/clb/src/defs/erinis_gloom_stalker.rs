use crate::helpers::*;
use crate::ids::ERINIS_GLOOM_STALKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Erinis, Gloom Stalker: Deathtouch
// Whenever Erinis attacks, return target land card from your graveyard to the battlefield.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ERINIS_GLOOM_STALKER, "Erinis, Gloom Stalker", "{2}{G}", &["Halfling", "Ranger"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Deathtouch, Keyword::ChooseABackground])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Land)
                        .you_own(),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            )
            .with_text("Whenever Erinis attacks, return target land card from your graveyard to the battlefield."),
        )
}
