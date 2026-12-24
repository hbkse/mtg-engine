use crate::helpers::*;
use crate::ids::SECURITY_BLOCKADE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Security Blockade: Enchant land
// When this Aura enters, create a 2/2 white Knight creature token with vigilance.
// Enchanted land has "{T}: Prevent the next 1 damage that would be dealt to you this turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SECURITY_BLOCKADE,
        "Security Blockade",
        "{2}{W}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("rtr", token_ids::KNIGHT_2_2_WHITE_VIGILANCE),
            1,
        ))
        .with_text(
            "When this Aura enters, create a 2/2 white Knight creature token with vigilance.",
        ),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                    .next(Amount::Fixed(1))
                    .effect(),
            )
            .with_text("{T}: Prevent the next 1 damage that would be dealt to you this turn."),
        ),
    }))
}
