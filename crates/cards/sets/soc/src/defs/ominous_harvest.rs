use crate::helpers::*;
use crate::ids::OMINOUS_HARVEST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ominous Harvest: Gravestorm (When you cast this spell, copy it for each permanent put into a graveyard from the battlefield this turn.)
// Target player draws a card and loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OMINOUS_HARVEST, "Ominous Harvest", "{2}{B}")
        .with_ability(Ability::gravestorm())
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
                lose(1, PlayerRef::Target(0)),
            ]),
        )
}
