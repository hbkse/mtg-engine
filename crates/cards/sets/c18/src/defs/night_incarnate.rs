use crate::helpers::*;
use crate::ids::NIGHT_INCARNATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Night Incarnate: Deathtouch
// When this creature leaves the battlefield, all creatures get -3/-3 until end of turn.
// Evoke {3}{B} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHT_INCARNATE,
        "Night Incarnate",
        "{4}{B}",
        &["Elemental"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-3),
                toughness: Amount::Fixed(-3),
            },
        )
        .with_text(
            "When this creature leaves the battlefield, all creatures get -3/-3 until end of turn.",
        ),
    )
    .evoke("{3}{B}")
}
