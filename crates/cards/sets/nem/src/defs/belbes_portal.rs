use crate::helpers::*;
use crate::ids::BELBES_PORTAL;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Belbe's Portal: As this artifact enters, choose a creature type.
// {3}, {T}: You may put a creature card of the chosen type from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BELBES_PORTAL, "Belbe's Portal", "{5}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        add_to_chosen: false,
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_hand()
                            .you_own()
                            .with_type(CardType::Creature)
                            .chosen_type(),
                        count: Amount::Fixed(1),
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            )
            .with_text("{3}, {T}: You may put a creature card of the chosen type from your hand onto the battlefield."),
        )
}
