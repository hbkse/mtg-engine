use crate::ids::ELDER_BRAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Elder Brain: Menace
// Whenever this creature attacks a player, exile all cards from that player's hand, then they draw that many cards. You may play lands and cast spells from among the exiled cards for as long as they remain exiled. If you cast a spell this way, you may spend mana as though it were mana of any color to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELDER_BRAIN, "Elder Brain", "{5}{B}{B}", &["Horror"], 6, 6)
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            // A player, not a planeswalker or battle (rule 508.1b), who is
            // then the defending player (508.5).
            Trigger::attacks(
                ObjectFilter::attached_self().attacking_player(ControllerFilter::Opponent),
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::DefendingPlayer),
                ))
                .named("exiled"),
                Effect::DrawCards {
                    player: PlayerRef::DefendingPlayer,
                    count: Amount::named("exiled"),
                },
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        any_color: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever this creature attacks a player, exile all cards from that player's hand, then they draw that many cards. You may play lands and cast spells from among the exiled cards for as long as they remain exiled. If you cast a spell this way, you may spend mana as though it were mana of any color to cast it."),
    )
}
