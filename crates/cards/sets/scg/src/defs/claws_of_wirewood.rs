use crate::ids::CLAWS_OF_WIREWOOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Claws of Wirewood: Claws of Wirewood deals 3 damage to each creature with flying and each player.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLAWS_OF_WIREWOOD, "Claws of Wirewood", "{3}{G}")
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::Fixed(3),
            },
        )
        .with_ability(Ability::cycling("{2}"))
}
