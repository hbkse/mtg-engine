use crate::ids::FEAR_OF_IMPOSTORS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Fear of Impostors: Flash
// When this creature enters, counter target spell. Its controller manifests dread. (That player looks at the top two cards of their library, then puts one onto the battlefield face down as a 2/2 creature and the other into their graveyard. If it's a creature card, it can be turned face up any time for its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_IMPOSTORS,
        "Fear of Impostors",
        "{1}{U}{U}",
        &["Nightmare"],
        3,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::spell()],
            Effect::seq(vec![
                Effect::counter(0),
                Effect::manifest_dread_by(PlayerRef::ControllerOfTarget(0)),
            ]),
        )
        .with_text(
            "When this creature enters, counter target spell. Its controller manifests dread.",
        ),
    )
}
