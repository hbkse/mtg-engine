use crate::ids::SEASON_OF_WEAVING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Season of Weaving: Choose up to five {P} worth of modes. You may choose the same mode more than once.
// {P} — Draw a card.
// {P}{P} — Choose an artifact or creature you control. Create a token that's a copy of it.
// {P}{P}{P} — Return each nonland, nontoken permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEASON_OF_WEAVING, "Season of Weaving", "{4}{U}{U}").pawprint_modes(
        5,
        vec![
            (1, vec![], Effect::draw(1)),
            (
                2,
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent()
                            .any_type(&[CardType::Artifact, CardType::Creature])
                            .you_control(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::named("chosen"),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: false,
                    },
                ]),
            ),
            (
                3,
                vec![],
                Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::permanent()
                        .not_type(CardType::Land)
                        .token(false),
                )),
            ),
        ],
    )
}
