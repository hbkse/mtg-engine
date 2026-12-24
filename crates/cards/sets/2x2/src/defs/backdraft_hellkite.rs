use crate::helpers::*;
use crate::ids::BACKDRAFT_HELLKITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Backdraft Hellkite: Flying
// Whenever this creature attacks, each instant and sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BACKDRAFT_HELLKITE, "Backdraft Hellkite", "{3}{R}{R}", &["Dragon"], 4, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::GainFlashbackForManaCost {
                what: Objects::Matching(instant_or_sorcery_in_your_graveyard()),
            },
        )
        .with_text("Whenever this creature attacks, each instant and sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost."),
    )
}
