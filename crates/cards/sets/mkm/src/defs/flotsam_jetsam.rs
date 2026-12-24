use crate::ids::FLOTSAM_JETSAM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Flotsam // Jetsam
// Flotsam ({1}{G/U}, Instant): Mill three cards. Investigate.
// Jetsam ({4}{U/B}{U/B}, Sorcery): Each opponent mills three cards, then you may cast a spell from each opponent's graveyard without paying its mana cost. If a spell cast this way would be put into a graveyard, exile it instead.
pub fn card() -> CardDefinition {
    let id = FLOTSAM_JETSAM;
    // Rules 709.1 / 709.3b: a split card, each half with its own type line.
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Flotsam", "{1}{G/U}").spell(
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::investigate(),
            ]),
        ),
        CardDefinition::sorcery(id, "Jetsam", "{4}{U/B}{U/B}").spell(
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::EachOpponent,
                    count: Amount::Fixed(3),
                },
                // Rule 608.2g: for each opponent, the caster may choose a
                // card in that player's graveyard and cast it as Jetsam
                // resolves (lands can't be cast, 305.9; timing ignored).
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: ObjectFilter::card_in_graveyard()
                                .controlled_by_that_player()
                                .not_type(CardType::Land),
                            count: Amount::Fixed(1),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: true,
                            together: vec![],
                        }
                        .named("chosen"),
                        Effect::CastIfAble {
                            less: 0,
                            what: Objects::named("chosen"),
                            player: PlayerRef::Controller,
                            free: true,
                            optional: true,
                            exiled_instead_of_graveyard: true,
                            cost: None,
                            any_mana: false,
                            transformed: false,
                            face_down: false,
                            spell_max_mana_value: None,
                            spells: None,
                        },
                    ])),
                },
            ]),
        ),
    )
}
