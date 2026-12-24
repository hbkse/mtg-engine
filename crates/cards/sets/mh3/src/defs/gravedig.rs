use crate::helpers::*;
use crate::ids::GRAVEDIG;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gravedig: Choose one —
// • Target player creates a 2/2 black Zombie creature token.
// • Return target creature card from your graveyard to your hand.
// Entwine {2} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRAVEDIG, "Gravedig", "{1}{B}")
        .with_ability(Ability::entwine("{2}"))
        .modal(vec![
            (
                vec![TargetSpec::player()],
                Effect::create_tokens_for(
                    PlayerRef::Target(0),
                    token("mh3", token_ids::ZOMBIE_2_2_BLACK),
                    Amount::Fixed(1),
                ),
            ),
            (
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        ])
}
