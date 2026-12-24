use crate::ids::GLAREWIELDER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Glarewielder: Haste
// When this creature enters, up to two target creatures can't block this turn.
// Evoke {1}{R} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLAREWIELDER,
        "Glarewielder",
        "{4}{R}",
        &["Elemental", "Shaman"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
        )
        .with_text("When this creature enters, up to two target creatures can't block this turn."),
    )
    .evoke("{1}{R}")
}
