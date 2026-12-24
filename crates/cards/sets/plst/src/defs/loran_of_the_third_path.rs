use crate::helpers::*;
use crate::ids::LORAN_OF_THE_THIRD_PATH;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Loran of the Third Path: Vigilance
// When Loran enters, destroy up to one target artifact or enchantment.
// {T}: You and target opponent each draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORAN_OF_THE_THIRD_PATH,
        "Loran of the Third Path",
        "{2}{W}",
        &["Human", "Artificer"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_enchantment()).optional()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When Loran enters, destroy up to one target artifact or enchantment."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("{T}: You and target opponent each draw a card."),
    )
}
