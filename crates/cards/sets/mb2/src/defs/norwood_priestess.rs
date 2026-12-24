use crate::ids::NORWOOD_PRIESTESS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Norwood Priestess: {T}: You may put a green creature card from your hand onto the battlefield. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    let Ability::Activated(ability) = Ability::activated(
    vec![Cost::Tap],
    vec![],
    Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::HandOf(PlayerRef::Controller),
        filter: ObjectFilter::card_in_hand()
            .with_type(CardType::Creature)
            .color(Color::Green),
        min: 0,
        max: 1,
        destination: CardDestination::Battlefield,
        rest: RestDestination::Stay,
        together: vec![],
    },
    )
    .with_text("{T}: You may put a green creature card from your hand onto the battlefield. Activate only during your turn, before attackers are declared.") else {
    unreachable!()
    };
    CardDefinition::creature(
        NORWOOD_PRIESTESS,
        "Norwood Priestess",
        "{2}{G}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        // Rules 506.8a / 602.1b.
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::BeforeAttackersDeclared,
        ])),
        ..ability
    }))
}
