use crate::ids::CEASE_DESIST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cease // Desist
// Cease ({1}{B/G}, Instant): Exile up to two target cards from a single graveyard. Target player gains 2 life and draws a card.
// Desist ({4}{G/W}{G/W}, Sorcery): Destroy all artifacts and enchantments.
pub fn card() -> CardDefinition {
    let id = CEASE_DESIST;
    // Rules 709.1 / 709.3b: a split card, each half with its own type line.
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Cease", "{1}{B/G}").spell(
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard()).optional(),
                TargetSpec::object(ObjectFilter::card_in_graveyard())
                    .optional()
                    .same_zone_as(0),
                TargetSpec::player(),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::exile(Objects::Target(1)),
                Effect::GainLife {
                    player: PlayerRef::Target(2),
                    amount: Amount::Fixed(2),
                },
                Effect::DrawCards {
                    player: PlayerRef::Target(2),
                    count: Amount::Fixed(1),
                },
            ]),
        ),
        CardDefinition::sorcery(id, "Desist", "{4}{G/W}{G/W}").spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )),
        ),
    )
}
