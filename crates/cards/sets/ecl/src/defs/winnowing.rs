use crate::ids::WINNOWING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Winnowing: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// For each player, you choose a creature that player controls. Then each player sacrifices all other creatures they control that don't share a creature type with the chosen creature they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WINNOWING, "Winnowing", "{4}{W}{W}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::creature().controlled_by_that_player(),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                Effect::sacrifice_by(
                    Objects::Matching(
                        ObjectFilter::creature()
                            .other_than(Objects::named("chosen"))
                            .except(ObjectFilter::creature().shares_with_its_controllers(
                                SharedQuality::CreatureType,
                                ObjectFilter::creature().among(Objects::named("chosen")),
                            )),
                    ),
                    PlayerRef::EachPlayer,
                ),
            ]),
        )
}
