use crate::ids::ROT_FARM_MORTIPEDE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rot Farm Mortipede: Whenever one or more creature cards leave your graveyard, this creature gets +1/+0 and gains menace and lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROT_FARM_MORTIPEDE, "Rot Farm Mortipede", "{3}{B}", &["Insect"], 3, 4)
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .you_own()
                                .with_type(CardType::Creature),
                        ),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(1, 0),
                    Effect::gain_keyword(Objects::This, Keyword::Menace),
                    Effect::gain_keyword(Objects::This, Keyword::Lifelink),
                ]),
            )
            .with_text("Whenever one or more creature cards leave your graveyard, this creature gets +1/+0 and gains menace and lifelink until end of turn."),
        )
}
