use crate::ids::VODALIAN_WAR_MACHINE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter};

// Vodalian War Machine: Defender
// Tap an untapped Merfolk you control: This creature can attack this turn as though it didn't have defender.
// Tap an untapped Merfolk you control: This creature gets +2/+1 until end of turn.
// When this creature dies, destroy all Merfolk tapped this turn to pay for its abilities.
pub fn card() -> CardDefinition {
    let merfolk = || {
        Cost::tap_matching(
            ObjectFilter::permanent().subtype("Merfolk").you_control(),
            1,
        )
    };
    CardDefinition::creature(
        VODALIAN_WAR_MACHINE,
        "Vodalian War Machine",
        "{1}{U}{U}",
        &["Wall"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![merfolk()],
            vec![],
            Effect::gain_ability(
                Objects::This,
                Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                    filter: ObjectFilter::attached_self(),
                }),
            ),
        )
        .with_text("Tap an untapped Merfolk you control: This creature can attack this turn as though it didn't have defender."),
    )
    .with_ability(
        Ability::activated(vec![merfolk()], vec![], Effect::pump_self(2, 1))
            .with_text("Tap an untapped Merfolk you control: This creature gets +2/+1 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .subtype("Merfolk")
                    .events_this_turn(
                        EventFilter::new(EventKind::Tapped)
                            .source(ObjectFilter::in_zone(FilterZone::Any).among(Objects::This)),
                        EventRole::Object,
                    ),
            )),
        )
        .with_text("When this creature dies, destroy all Merfolk tapped this turn to pay for its abilities."),
    )
}
