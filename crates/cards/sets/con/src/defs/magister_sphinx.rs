use crate::ids::MAGISTER_SPHINX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Magister Sphinx: Flying
// When this creature enters, target player's life total becomes 10.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGISTER_SPHINX,
        "Magister Sphinx",
        "{4}{W}{U}{B}",
        &["Sphinx"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::SetLifeTotal {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(10),
            },
        )
        .with_text("When this creature enters, target player's life total becomes 10."),
    )
}
