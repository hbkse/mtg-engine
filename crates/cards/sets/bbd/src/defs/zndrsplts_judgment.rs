use crate::ids::ZNDRSPLTS_JUDGMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Zndrsplt's Judgment: For each player, choose friend or foe. Each friend creates a token that's a copy of a creature they control. Each foe returns a creature they control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ZNDRSPLTS_JUDGMENT, "Zndrsplt's Judgment", "{4}{U}")
        // Rules 101.4 / 608.2d: each choice in turn order, then what the friends
        // (and next the foes) do happens at the same time.
        .spell(
            vec![],
            Effect::friend_or_foe(
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachFriend,
                        effect: Box::new(Effect::ChooseObjects {
                            chooser: PlayerRef::ThatPlayer,
                            filter: ObjectFilter::creature().controlled_by_that_player(),
                            count: Amount::Fixed(1),
                            add_to_chosen: true,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }),
                    }
                    .named("copied"),
                    Effect::CreateTokenCopies {
                        of: Objects::named("copied"),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: Some(PlayerRef::ItsController),
                        except: Default::default(),
                        attached_to: None,
                        tapped: false,
                    },
                ]),
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachFoe,
                        effect: Box::new(Effect::ChooseObjects {
                            chooser: PlayerRef::ThatPlayer,
                            filter: ObjectFilter::creature().controlled_by_that_player(),
                            count: Amount::Fixed(1),
                            add_to_chosen: true,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }),
                    }
                    .named("returned"),
                    Effect::ReturnToHand(Objects::named("returned")),
                ]),
            ),
        )
}
