use crate::helpers::*;
use crate::ids::NERD_RAGE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Nerd Rage: Enchant creature
// When this Aura enters, draw two cards.
// Enchanted creature has "You have no maximum hand size" and "Whenever this creature attacks, if you have ten or more cards in hand, it gets +10/+10 until end of turn."
pub fn card() -> CardDefinition {
    let grant = |ability: Ability| {
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(ability),
        })
    };
    CardDefinition::aura(NERD_RAGE, "Nerd Rage", "{2}{U}", ObjectFilter::creature())
        .with_ability(
            Ability::when_enters(Effect::draw(2)).with_text("When this Aura enters, draw two cards."),
        )
        .with_ability(grant(Ability::Static(StaticAbility::NoMaximumHandSize)))
        .with_ability(grant(
            Ability::triggered_if(
                Trigger::this_attacks(),
                cards_in_hand_at_least(10),
                vec![],
                Effect::pump_self(10, 10),
            )
            .with_text("Whenever this creature attacks, if you have ten or more cards in hand, it gets +10/+10 until end of turn."),
        ))
}
