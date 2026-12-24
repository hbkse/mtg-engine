use crate::helpers::*;
use crate::ids::BALEFANG_THE_UNSLAYABLE;
use crate::ids::BANESLAYER_ANGEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Balefang the Unslayable: Flying, trample, protection from Angels and from Archons
// Players can't gain life.
// When Balefang enters, target opponent creates a tapped Baneslayer Angel token. The token is goaded for the rest of the game. (It's a {3}{W}{W} 5/5 Angel creature with flying, first strike, lifelink, and protection from Demons and from Dragons.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BALEFANG_THE_UNSLAYABLE, "Balefang the Unslayable", "{3}{R}{R}", &["Demon", "Dragon"], 5, 5)
        .legendary()
        .with_keywords(&[Keyword::Flying, Keyword::Trample])
        // Rule 702.16g: one protection ability per quality.
        .with_ability(protection_from_type("Angel"))
        .with_ability(protection_from_type("Archon"))
        .with_ability(Ability::Static(StaticAbility::cant_gain_life(Who::Any)))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::create_tokens_for(PlayerRef::Target(0), baneslayer_angel(), Amount::Fixed(1))
                        .tapped()
                        .named("created"),
                    Effect::goaded_for(Objects::named("created"), Effect::for_the_rest_of_the_game),
                ]),
            )
            .with_text("When Balefang enters, target opponent creates a tapped Baneslayer Angel token. The token is goaded for the rest of the game."),
        )
}

fn protection_from_type(subtype: &str) -> Ability {
    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).subtype(subtype))
}

/// A Baneslayer Angel token (rule 111.11): the card's characteristics, its
/// mana cost included.
fn baneslayer_angel() -> CardDefinition {
    let mut token = CardDefinition::creature(
        BANESLAYER_ANGEL,
        "Baneslayer Angel",
        "{3}{W}{W}",
        &["Angel"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike, Keyword::Lifelink])
    .with_ability(protection_from_type("Demon"))
    .with_ability(protection_from_type("Dragon"));
    token.is_token = true;
    token
}
