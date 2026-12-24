use crate::ids::WITCHBANE_ORB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Witchbane Orb: When this artifact enters, destroy all Curses attached to you.
// You have hexproof. (You can't be the target of spells or abilities your opponents control, including Aura spells.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WITCHBANE_ORB, "Witchbane Orb", "{4}")
        .with_ability(
            Ability::when_enters(Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .subtype("Curse")
                    .with(Predicate::AttachedToPlayer(ControllerFilter::You)),
            )))
            .with_text("When this artifact enters, destroy all Curses attached to you."),
        )
        .with_ability(Ability::Static(StaticAbility::you_have(Ability::Keyword(
            Keyword::Hexproof,
        ))))
}
