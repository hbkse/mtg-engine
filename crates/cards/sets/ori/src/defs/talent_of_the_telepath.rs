use crate::helpers::*;
use crate::ids::TALENT_OF_THE_TELEPATH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Talent of the Telepath: Target opponent reveals the top seven cards of their library. You may cast an instant or sorcery spell from among them without paying its mana cost. Then that player puts the rest into their graveyard.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, you may cast up to two instant and/or sorcery spells from among the revealed cards instead of one.
pub fn card() -> CardDefinition {
    // The revealed cards stay where they are (rule 701.20b); casting one
    // takes it from the library.
    let revealed = || ObjectFilter::card_in_library().among(Objects::named("taken"));
    let cast_up_to = |n| Effect::CastAnyNumber {
        what: Objects::Matching(revealed().any_type(&[CardType::Instant, CardType::Sorcery])),
        free: true,
        play_lands: false,
        spells: None,
        max_total_mana_value: None,
        exiled_instead_of_graveyard: false,
        max: Some(n),
    };
    CardDefinition::sorcery(
        TALENT_OF_THE_TELEPATH,
        "Talent of the Telepath",
        "{2}{U}{U}",
    )
    .spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryOf {
                    of: PlayerRef::Target(0),
                    count: 7,
                },
                filter: ObjectFilter::in_zone(FilterZone::Any),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            // Rule 701.20a: every player sees them.
            Effect::Reveal(Objects::named("taken")),
            // Rule 608.2g: cast while this resolves. Spell mastery (an
            // ability word, rule 207.2c) is checked as it resolves.
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(instant_or_sorcery_in_your_graveyard()),
                    n: 2,
                },
                cast_up_to(2),
                cast_up_to(1),
            ),
            Effect::PutIntoGraveyard(Objects::Matching(revealed())),
        ]),
    )
}
