use crate::helpers::*;
use crate::ids::PUPU_UFO;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// PuPu UFO: Flying
// {T}: You may put a land card from your hand onto the battlefield.
// {3}: Until end of turn, this creature's base power becomes equal to the number of Towns you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PUPU_UFO, "PuPu UFO", "{2}", &["Construct", "Alien"], 0, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // Rule 305.4: putting a land onto the battlefield isn't playing it.
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("{T}: You may put a land card from your hand onto the battlefield."),
        )
        .with_ability(
            // Rules 613.4b / 608.2h: only the base power, counted as it
            // resolves.
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::set_base_power(
                    Objects::This,
                    count(ObjectFilter::permanent().subtype("Town").you_control()),
                    true,
                ),
            )
            .with_text("{3}: Until end of turn, this creature's base power becomes equal to the number of Towns you control."),
        )
}
