use crate::helpers::*;
use crate::ids::CLATTERING_AUGUR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Clattering Augur: This creature can't block.
// When this creature enters, you draw a card and you lose 1 life.
// {2}{B}{B}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLATTERING_AUGUR,
        "Clattering Augur",
        "{1}{B}",
        &["Skeleton", "Shaman"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            lose(1, PlayerRef::Controller),
        ]))
        .with_text("When this creature enters, you draw a card and you lose 1 life."),
    )
    .with_ability(graveyard_ability(
        vec![mana("{2}{B}{B}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{B}{B}: Return this card from your graveyard to your hand.",
    ))
}
