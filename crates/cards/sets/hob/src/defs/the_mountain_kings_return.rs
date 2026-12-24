use crate::helpers::*;
use crate::ids::THE_MOUNTAIN_KINGS_RETURN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// The Mountain-king's Return: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)
// II — Return target creature card with mana value 3 or less from your graveyard to the battlefield.
// III — Put a +1/+1 counter on up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_MOUNTAIN_KINGS_RETURN, "The Mountain-king's Return", "{2}{W}")
        .with_ability(
            Ability::chapter(&[1], vec![], Effect::recruit())
                .with_text("I — Recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)"),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::object(creature_card_in_your_graveyard().max_mana_value(3))],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("II — Return target creature card with mana value 3 or less from your graveyard to the battlefield."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::creature().optional()],
                plus_counter(0),
            )
            .with_text("III — Put a +1/+1 counter on up to one target creature."),
        )
}
