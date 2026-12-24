use crate::helpers::instant_or_sorcery_in_your_graveyard;
use crate::ids::REPOSITORY_SKAAB;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Repository Skaab: Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REPOSITORY_SKAAB, "Repository Skaab", "{3}{U}", &["Zombie"], 3, 3)
        .with_ability(Ability::exploit())
        .with_ability(
            Ability::triggered(
                Trigger::exploits(ObjectFilter::creature()),
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this creature exploits a creature, return target instant or sorcery card from your graveyard to your hand."),
        )
}
