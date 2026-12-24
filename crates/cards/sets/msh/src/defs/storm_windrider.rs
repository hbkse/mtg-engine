use crate::ids::STORM_WINDRIDER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Storm, Windrider: Flying
// Creatures with flying can't attack you or block creatures you control.
// Whenever you cast a spell that targets one or more creatures, those creatures gain flying until end of turn.
pub fn card() -> CardDefinition {
    let fliers = || ObjectFilter::creature().with_keyword(Keyword::Flying);
    CardDefinition::creature(
        STORM_WINDRIDER,
        "Storm, Windrider",
        "{1}{G}{W}{W}",
        &["Mutant", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: fliers(),
        restriction: Restriction::cant_attack_player(Who::You),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: fliers(),
        restriction: Restriction::CantBlockCreatures(ObjectFilter::creature().you_control()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().targeting(ObjectFilter::creature()),
            ),
            vec![],
            // Rule 115.1: "those creatures" are the spell's creature
            // targets.
            Effect::gain_ability(
                Objects::Matching(ObjectFilter::creature().targeted_by(Objects::Triggering)),
                Ability::Keyword(Keyword::Flying),
            ),
        )
        .with_text("Whenever you cast a spell that targets one or more creatures, those creatures gain flying until end of turn."),
    )
}
