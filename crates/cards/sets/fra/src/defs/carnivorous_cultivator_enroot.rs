use crate::ids::CARNIVOROUS_CULTIVATOR_ENROOT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Carnivorous Cultivator: Deathtouch. This creature enters prepared. Whenever this creature deals combat damage to a player, return target land card from your graveyard to your hand.
// // Enroot: Search your library for a land card, put it into your graveyard, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARNIVOROUS_CULTIVATOR_ENROOT,
        "Carnivorous Cultivator",
        "{1}{G}",
        &["Elf", "Warlock"],
        2,
        3,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::enters_prepared())
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(Land)
                    .you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever this creature deals combat damage to a player, return target land card from your graveyard to your hand."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(CARNIVOROUS_CULTIVATOR_ENROOT, "Enroot", "{G}").spell(
            vec![],
            Effect::search_library(ObjectFilter::card_in_library().with_type(Land), 1, CardDestination::Graveyard),
        ),
    )
}
