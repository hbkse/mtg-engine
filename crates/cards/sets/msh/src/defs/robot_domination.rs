use crate::helpers::*;
use crate::ids::ROBOT_DOMINATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Robot Domination: Whenever one or more creature cards are put into your graveyard from anywhere, you draw a card, lose 1 life, and put a plan counter on this enchantment.
// When the third plan counter is put on this enchantment, sacrifice it and create three 2/2 colorless Robot Villain artifact creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ROBOT_DOMINATION, "Robot Domination", "{3}{B}")
        .with_subtypes(&["Plan"])
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Any)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Creature)
                                .you_own()
                                .token(false),
                        ),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    lose(1, PlayerRef::Controller),
                    put_counters(Objects::This, named("plan"), 1),
                ]),
            )
            .with_text("Whenever one or more creature cards are put into your graveyard from anywhere, you draw a card, lose 1 life, and put a plan counter on this enchantment."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::nth_counter_put(ObjectFilter::attached_self(), named("plan"), 3),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::create_tokens(token("msh", token_ids::ROBOT_VILLAIN), 3),
                ]),
            )
            .with_text("When the third plan counter is put on this enchantment, sacrifice it and create three 2/2 colorless Robot Villain artifact creature tokens."),
        )
}
