use crate::helpers::*;
use crate::ids::CIRDAN_THE_SHIPWRIGHT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Círdan the Shipwright: Vigilance
// Secret council — Whenever Círdan enters or attacks, each player secretly votes for a player, then those votes are revealed. Each player draws a card for each vote they received. Each player who received no votes may put a permanent card from their hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CIRDAN_THE_SHIPWRIGHT, "Círdan the Shipwright", "{3}{G}{U}", &["Elf", "Noble"], 3, 4).legendary()
.with_keywords(&[Keyword::Vigilance])
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]), vec![], Effect::seq(vec![
    Effect::vote_for_player(PlayerRef::EachPlayer).secretly(),
    Effect::ForEachPlayer {
        players: PlayerRef::EachPlayer,
        effect: Box::new(Effect::DrawCards { player: PlayerRef::ThatPlayer, count: Amount::votes_for_player(PlayerRef::ThatPlayer) }),
    },
    // By ruling, one player after the other, each card entering at once.
    Effect::ForEachPlayer {
        players: PlayerRef::EachPlayer,
        effect: Box::new(Effect::when(
            Condition::Not(Box::new(Condition::AmountAtLeast { amount: Amount::votes_for_player(PlayerRef::ThatPlayer), n: 1 })),
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: permanent_card(FilterZone::Hand).owned_by(ControllerFilter::ThatPlayer),
                    count: Amount::Fixed(1), add_to_chosen: false, per_type: false, up_to: true, together: vec![],
                }.named("chosen"),
                Effect::PutOntoBattlefield { what: Objects::named("chosen"), owner_controls: true, under: None, attached_to: None, tapped: false, counters: vec![] },
            ]),
        )),
    },
])).with_text("Secret council — Whenever Círdan enters or attacks, each player secretly votes for a player, then those votes are revealed. Each player draws a card for each vote they received. Each player who received no votes may put a permanent card from their hand onto the battlefield."))
}
