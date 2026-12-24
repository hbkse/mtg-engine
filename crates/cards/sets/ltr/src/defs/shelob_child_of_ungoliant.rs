use crate::helpers::*;
use crate::ids::SHELOB_CHILD_OF_UNGOLIANT;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Shelob, Child of Ungoliant: Deathtouch, ward {2}
// Other Spiders you control have deathtouch and ward {2}.
// Whenever another creature dealt damage this turn by a Spider you controlled dies, create a token that's a copy of that creature, except it's a Food artifact with "{2}, {T}, Sacrifice this token: You gain 3 life," and it loses all other card types.
pub fn card() -> CardDefinition {
    let spiders = || {
        ObjectFilter::permanent()
            .subtype("Spider")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        SHELOB_CHILD_OF_UNGOLIANT,
        "Shelob, Child of Ungoliant",
        "{4}{B}{G}",
        &["Spider", "Demon"],
        8,
        8,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::grant(spiders(), Keyword::Deathtouch))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: spiders(),
        ability: Box::new(Ability::ward("{2}", 0)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other().events_this_turn(
                // The source as it dealt the damage.
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::permanent().subtype("Spider"))
                    .with(EventPredicate::SourceControlledThen(Who::You)),
                EventRole::Object,
            )),
            vec![],
            // Rules 603.10a, 707.9b: copied as it last existed on the
            // battlefield; 205.1b: the creature types go with the type.
            token_copy(
                Objects::Triggering,
                CopyExceptions {
                    set_types: Some(vec![CardType::Artifact]),
                    set_subtypes: Some(strings(&["Food"])),
                    add_abilities: vec![food_ability("token")],
                    ..Default::default()
                },
            ),
        )
        .with_text("Whenever another creature dealt damage this turn by a Spider you controlled dies, create a token that's a copy of that creature, except it's a Food artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life,\" and it loses all other card types."),
    )
}
