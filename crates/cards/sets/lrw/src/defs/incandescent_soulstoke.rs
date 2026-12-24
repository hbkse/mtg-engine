use crate::helpers::*;
use crate::ids::INCANDESCENT_SOULSTOKE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Incandescent Soulstoke: Other Elemental creatures you control get +1/+1.
// {1}{R}, {T}: You may put an Elemental creature card from your hand onto the battlefield. That creature gains haste until end of turn. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INCANDESCENT_SOULSTOKE,
        "Incandescent Soulstoke",
        "{2}{R}",
        &["Elemental", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Elemental").other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand()
                        .with_type(CardType::Creature)
                        .subtype("Elemental"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::gain_keyword(Objects::named("taken"), Keyword::Haste),
                // Rule 603.7c: the delayed trigger follows the creature.
                at_next_end_step(Effect::sacrifice(Objects::named("taken"))),
            ]),
        )
        .with_text("{1}{R}, {T}: You may put an Elemental creature card from your hand onto the battlefield. That creature gains haste until end of turn. Sacrifice it at the beginning of the next end step."),
    )
}
