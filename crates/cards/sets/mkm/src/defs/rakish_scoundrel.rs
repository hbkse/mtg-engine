use crate::ids::RAKISH_SCOUNDREL;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rakish Scoundrel: Deathtouch
// When this creature enters or is turned face up, target creature gains indestructible until end of turn.
// Disguise {4}{B/G}{B/G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKISH_SCOUNDREL,
        "Rakish Scoundrel",
        "{2}{B}{G}",
        &["Elf", "Rogue"],
        3,
        3,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::turned_face_up()]),
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Indestructible),
        )
        .with_text("When this creature enters or is turned face up, target creature gains indestructible until end of turn."),
    )
    .with_ability(Ability::disguise("{4}{B/G}{B/G}"))
}
