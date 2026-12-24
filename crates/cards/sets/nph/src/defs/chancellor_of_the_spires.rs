use crate::ids::CHANCELLOR_OF_THE_SPIRES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Chancellor of the Spires: You may reveal this card from your opening hand. If you do, at the beginning of the first upkeep, each opponent mills seven cards.
// Flying
// When this creature enters, you may cast target instant or sorcery card from an opponent's graveyard without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANCELLOR_OF_THE_SPIRES,
        "Chancellor of the Spires",
        "{4}{U}{U}{U}",
        &["Phyrexian", "Sphinx"],
        5,
        7,
    )
    .with_ability(Ability::Static(
        StaticAbility::may_reveal_from_opening_hand(Effect::Mill {
            player: PlayerRef::EachOpponent,
            count: Amount::Fixed(7),
        }),
    ))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .owned_by(ControllerFilter::Opponent)
                    .with_type(CardType::Instant)
                    .with_type(CardType::Sorcery),
            )],
            Effect::may_cast(Objects::Target(0), true),
        )
        .with_text("When this creature enters, you may cast target instant or sorcery card from an opponent's graveyard without paying its mana cost."),
    )
}
