use crate::ids::CLOUDTHRESHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cloudthresher: Flash
// Reach
// When this creature enters, it deals 2 damage to each creature with flying and each player.
// Evoke {2}{G}{G} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDTHRESHER,
        "Cloudthresher",
        "{2}{G}{G}{G}{G}",
        &["Elemental"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Reach])
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature().with(Predicate::Keyword(Keyword::Flying))),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::Fixed(2),
        })
        .with_text("When this creature enters, it deals 2 damage to each creature with flying and each player."),
    )
    .evoke("{2}{G}{G}")
}
