use crate::helpers::*;
use crate::ids::INSIDIOUS_ROOTS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Insidious Roots: Creature tokens you control have "{T}: Add one mana of any color."
// Whenever one or more creature cards leave your graveyard, create a 0/1 green Plant creature token, then put a +1/+1 counter on each Plant you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INSIDIOUS_ROOTS, "Insidious Roots", "{B}{G}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().token(true).you_control(),
            ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .you_own()
                                .with_type(CardType::Creature)
                                .token(false),
                        ),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("mkm", token_ids::PLANT_0_1_GREEN), 1),
                    plus_one_counter(Objects::Matching(
                        ObjectFilter::permanent().subtype("Plant").you_control(),
                    )),
                ]),
            )
            .with_text("Whenever one or more creature cards leave your graveyard, create a 0/1 green Plant creature token, then put a +1/+1 counter on each Plant you control."),
        )
}
