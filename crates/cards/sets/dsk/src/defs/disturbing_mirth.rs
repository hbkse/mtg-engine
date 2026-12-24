use crate::ids::DISTURBING_MIRTH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Disturbing Mirth: When this enchantment enters, you may sacrifice another enchantment or creature. If you do, draw two cards.
// When you sacrifice this enchantment, manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DISTURBING_MIRTH, "Disturbing Mirth", "{B}{R}")
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature()
                        .with_type(CardType::Enchantment)
                        .you_control()
                        .other(),
                },
                then: Some(Box::new(Effect::draw(2))),
                otherwise: None,
            })
            .with_text("When this enchantment enters, you may sacrifice another enchantment or creature. If you do, draw two cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(ObjectFilter::attached_self()),
                vec![],
                Effect::manifest_dread(),
            )
            .with_text("When you sacrifice this enchantment, manifest dread."),
        )
}
