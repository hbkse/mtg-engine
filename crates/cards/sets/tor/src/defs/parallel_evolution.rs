use crate::ids::PARALLEL_EVOLUTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Parallel Evolution: For each creature token on the battlefield, its controller creates a token that's a copy of that creature.
// Flashback {4}{G}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PARALLEL_EVOLUTION, "Parallel Evolution", "{3}{G}{G}")
        .spell(
            vec![],
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::Matching(ObjectFilter::creature().token(true)),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: Some(PlayerRef::ItsController),
                except: Default::default(),
                tapped: false,
            },
        )
        .with_ability(Ability::flashback("{4}{G}{G}{G}"))
}
