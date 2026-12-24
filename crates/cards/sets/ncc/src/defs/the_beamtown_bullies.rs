use crate::helpers::*;
use crate::ids::THE_BEAMTOWN_BULLIES;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, TargetFilter, TargetSpec};

// The Beamtown Bullies: Vigilance, haste
// {T}: Target opponent whose turn it is puts target nonlegendary creature card from your graveyard onto the battlefield under their control. It gains haste. Goad it. At the beginning of the next end step, exile it. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_BEAMTOWN_BULLIES, "The Beamtown Bullies", "{1}{B}{R}{G}", &["Ogre", "Devil", "Warrior"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Vigilance, Keyword::Haste])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![
                    TargetSpec::with_filter(TargetFilter::PlayerWhere {
                        who: ControllerFilter::Opponent,
                        condition: Box::new(Condition::SamePlayer(PlayerRef::ThatPlayer, PlayerRef::ActivePlayer)),
                        only_as_chosen: false,
                    }),
                    TargetSpec::object(creature_card_in_your_graveyard().not_supertype(Supertype::Legendary)),
                ],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(1),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: Some(PlayerRef::Target(0)),
                        attached_to: None,
                    }
                    .named("entered"),
                    // Rule 611.2a: no duration, so indefinitely.
                    gains_keyword_indefinitely(Objects::named("entered"), Keyword::Haste),
                    Effect::goad(Objects::named("entered")),
                    Effect::delayed(DelayedAt::NextEndStep, Effect::exile(Objects::named("entered"))),
                ]),
            )
            .with_text("{T}: Target opponent whose turn it is puts target nonlegendary creature card from your graveyard onto the battlefield under their control. It gains haste. Goad it. At the beginning of the next end step, exile it."),
        )
}
