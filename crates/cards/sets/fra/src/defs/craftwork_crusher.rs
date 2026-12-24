use crate::helpers::*;
use crate::ids::CRAFTWORK_CRUSHER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Craftwork Crusher: Trample When this creature enters, choose two — • This creature deals 4 damage to target creature or planeswalker. • Create a 2/2 colorless Wizard Soldier creature token named Cadet. • Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAFTWORK_CRUSHER,
        "Craftwork Crusher",
        "{3}{R}{R}{G}{G}",
        &["Boar", "Construct"],
        7,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::this_enters(),
            None,
            2,
            vec![
                (
                    vec![TargetSpec::creature_or_planeswalker()],
                    Effect::damage(4, 0),
                ),
                (vec![], create_cadet()),
                (vec![], Effect::draw(1)),
            ],
        )
        .with_text("When this creature enters, choose two —\n• This creature deals 4 damage to target creature or planeswalker.\n• Create a 2/2 colorless Wizard Soldier creature token named Cadet.\n• Draw a card."),
    )
}
