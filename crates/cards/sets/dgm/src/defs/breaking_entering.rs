use crate::ids::BREAKING_ENTERING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Breaking // Entering
// Breaking ({U}{B}, Sorcery): Target player mills eight cards.
// Entering ({4}{B}{R}, Sorcery): Put a creature card from a graveyard onto the battlefield under your control. It gains haste until end of turn.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = BREAKING_ENTERING;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Breaking", "{U}{B}").spell(
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(8),
            },
        ),
        CardDefinition::sorcery(id, "Entering", "{4}{B}{R}")
            .spell(
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                        1,
                    )
                    .named("chosen"),
                    Effect::put_onto_battlefield(Objects::named("chosen")).named("entered"),
                    Effect::gain_keyword(
                        Objects::named("entered"),
                        mtg_engine_core::ability::Keyword::Haste,
                    ),
                ]),
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
