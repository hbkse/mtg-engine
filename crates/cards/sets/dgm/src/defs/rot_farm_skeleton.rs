use crate::helpers::*;
use crate::ids::ROT_FARM_SKELETON;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rot Farm Skeleton: This creature can't block.
// {2}{B}{G}, Mill four cards: Return this card from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROT_FARM_SKELETON, "Rot Farm Skeleton", "{2}{B}{G}", &["Plant", "Skeleton"], 4, 1).with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        graveyard_ability(
            vec![mana("{2}{B}{G}"), Cost::Mill(4)],
            Effect::put_onto_battlefield(Objects::This),
            None,
            "{2}{B}{G}, Mill four cards: Return this card from your graveyard to the battlefield. Activate only as a sorcery.",
        )
        .activate_only_as_sorcery(),
    )
}
