use crate::ids::VULCAN_MIND_MELD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Vulcan Mind-Meld: Target opponent looks at the top card of your library, then exiles it face down. You look at the top two cards of their library, then exile them face down. For each card exiled this way, the player who exiled it may play it for as long as it remains exiled. Mana of any type can be spent to cast spells this way.
pub fn card() -> CardDefinition {
    let top = |of: PlayerRef, n: i32| Objects::TopOfLibrary {
        of,
        count: Box::new(Amount::Fixed(n)),
    };
    let play = |player: Option<PlayerRef>| Effect::MayPlay {
        what: Objects::named("exiled"),
        choose: None,
        until: PlayUntil::WhileExiled,
        free: false,
        cast_only: false,
        terms: PlayTerms {
            player,
            any_mana: true,
            ..Default::default()
        },
    };
    CardDefinition::sorcery(VULCAN_MIND_MELD, "Vulcan Mind-Meld", "{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            // The opponent exiles your top card and may play it.
            Effect::ExileFaceDown(top(PlayerRef::Controller, 1)).named("exiled"),
            play(Some(PlayerRef::Target(0))),
            // You exile their top two and may play them.
            Effect::ExileFaceDown(top(PlayerRef::Target(0), 2)).named("exiled"),
            play(None),
        ]),
    )
}
