use crate::helpers::*;
use crate::ids::TO_THE_SLAUGHTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// To the Slaughter: Target player sacrifices a creature or planeswalker of their choice.
// Delirium — If there are four or more card types among cards in your graveyard, instead that player sacrifices a creature and a planeswalker of their choice.
pub fn card() -> CardDefinition {
    let sacrifices = |filter: ObjectFilter| Effect::PlayerSacrifices {
        player: PlayerRef::Target(0),
        filter,
        count: Amount::Fixed(1),
    };
    CardDefinition::instant(TO_THE_SLAUGHTER, "To the Slaughter", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::if_else(
            delirium(),
            Effect::seq(vec![
                sacrifices(ObjectFilter::creature()),
                sacrifices(planeswalker()),
            ]),
            sacrifices(creature_or_planeswalker()),
        ),
    )
}
